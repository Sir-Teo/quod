//! What is paid by a rule of two parts: so much at the start and so much for every hour, mile or guest; so much for the first
//! hour and so much for every further one. Every clause that tells one part puts it here, and a question joins them.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, join, Dims};
use crate::world::*;
use quod_num::Rat;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tariff {
    /// Who or what is paid
    pub who: Vec<usize>,
    pub thing: Kind,
    /// What is paid once
    pub fixed: Vec<Val>,
    /// What the first one costs, if it has a price of its own
    pub first: Option<Val>,
    /// So much for one of these: something that is counted, or a measure
    pub rate: Option<(Val, Kind, Dims, Rat)>,
}
/// The words for one more of the same
const MORE: [&str; 4] = ["further", "additional", "extra", "more"];
fn coin(n: &Np) -> bool {
    n.noun.is_empty() && n.of.is_none() && n.more == 0 && !n.other && n.rel.is_empty() && matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("money"))
}
impl Reader<'_> {
    /// An amount of money, also as "a booking fee of 3 euros" or a bare number behind another amount
    fn coin_of(&self, n: &Np) -> Option<Np> {
        if coin(n) { return Some(n.clone()) }
        if let (Amt::Num(x), true, Some(u)) = (&n.amt, n.noun.is_empty() && n.of.is_none() && n.more == 0 && n.rel.is_empty(), self.w.units.iter().find(|u| u.dims == dim("money"))) { return Some(Np { amt: Amt::Unit(x.clone(), u.clone()), ..n.clone() }) }
        let fee = ["fee", "charge", "surcharge", "deposit", "fare", "price"].contains(&n.noun.as_str()) && n.amt == Amt::No && n.det == "a";
        n.of.as_ref().filter(|o| fee && coin(o)).map(|o| Np { per: if o.per == Per::No { n.per.clone() } else { o.per.clone() }, post: n.post.iter().chain(&o.post).cloned().collect(), ..(**o).clone() })
    }
    /// "for each further hour", "per guest": one of what?
    fn one_of(&mut self, n: &Np) -> R<Option<(Kind, Dims, Rat)>> {
        if n.of.is_some() || !n.post.is_empty() || !n.rel.is_empty() || n.many || n.more != 0 { return Ok(None) }
        if let Amt::Unit(x, u) = &n.amt { return Ok(Some((Kind::default(), u.dims.clone(), x * &u.size))) }
        if n.amt != Amt::No || n.noun.is_empty() { return Ok(None) }
        let marks: Vec<String> = n.marks.iter().filter(|m| !MORE.contains(&m.as_str())).cloned().collect();
        if marks.is_empty() { if let Some(u) = self.b.unit(&n.noun).first() { return Ok(Some((Kind::default(), u.dims.clone(), u.size.clone()))) } }
        Ok(Some((self.kind(&Np { marks, det: String::new(), ..n.clone() })?, Dims::new(), int(1))))
    }
    /// One amount goes where it belongs: paid once, for the first one, or for each
    fn part_of_tariff(&mut self, n: &Np, tar: &mut Tariff, what: Option<&Np>) -> R<bool> {
        let per = match (&n.per, what) { (Per::Of(p), _) => Some((**p).clone()), (Per::No, Some(w)) if ["each", "every"].contains(&w.det.as_str()) => Some(w.clone()), (Per::Each, _) => return Ok(false), _ => None };
        let q = self.qty(&Np { per: Per::No, post: vec![], det: String::new(), ..n.clone() })?;
        if q.v.dims != dim("money") { return Ok(false) }
        if let Some(p) = per {
            let Some((k, d, size)) = self.one_of(&p)? else { return Ok(false) };
            if tar.rate.is_some() { return Ok(false) }
            let name = if d.is_empty() { show(&k, false) } else { "measure".into() };
            let v = self.told_var(&format!("price for each {name}"), &Val { p: q.v.times(&size.recip()).p, dims: join(&dim("money"), &d, -1) })?;
            self.w.note(format!("{} for each {}", self.number(&q.v), if d.is_empty() { name } else { crate::say::amount(&size, &d, None, "") }));
            tar.rate = Some((v, k, d, size));
            return Ok(true);
        }
        if what.is_some_and(|w| w.nth == Some(1)) {
            if tar.first.is_some() || !tar.fixed.is_empty() { return Ok(false) }
            self.w.note(format!("{} for the first one", self.number(&q.v)));
            tar.first = Some(self.told_var("the price for the first one", &q.v)?);
            return Ok(true);
        }
        // Paid once is what is for the start, and not for one of several
        if what.is_some_and(|w| number_in(w) || w.nth.is_some() || w.other || w.many || w.det == "each") || tar.first.is_some() { return Ok(false) }
        self.w.note(format!("{} is paid once", self.number(&q.v)));
        let v = self.told_var("what is paid once", &q.v)?;
        tar.fixed.push(v);
        Ok(true)
    }
    pub fn tariff(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not { return Ok(false) }
        if c.wh != Wh::No { return if self.w.tariff.is_some() { self.tariff_asked(pps, t) } else { Ok(false) } }
        if !c.modal.is_empty() || c.passive || !["cost", "charge", "take", "ask"].contains(&c.verb.as_str()) { return Ok(false) }
        let [.., o] = c.objs.as_slice() else { return Ok(false) };
        let all = if o.and.len() > 1 { o.and.clone() } else { vec![o.clone()] };
        let Some(coins) = all.iter().map(|n| self.coin_of(n)).collect::<Option<Vec<_>>>() else { return Ok(false) };
        if c.objs.len() > 1 && !c.objs[..c.objs.len() - 1].iter().all(|x| ["me", "us", "him", "her", "them", "you"].contains(&x.pron.as_str())) { return Ok(false) }
        // Which words say that the price has two parts
        let plus = pps.iter().any(|p| ["plus", "and"].contains(&p.prep.as_str()) && self.coin_of(&p.np).is_some());
        let first = pps.iter().any(|p| p.prep == "for" && p.np.nth == Some(1) && !p.np.many);
        let going = c.short && self.w.tariff.is_some();
        let each = |n: &Np| n.per != Per::No && !matches!(n.per, Per::Each);
        let every = coins.iter().any(each) || pps.iter().any(|p| p.prep == "for" && p.np.det == "each");
        // "costs 3 euros and then 2 euros per kilometre"
        let later = c.short && every && c.verb == "cost" && self.w.tariff.is_none() && self.prices().len() == 1 && self.w.lines.len() == 1 && c.subj.as_ref().is_some_and(|s| self.kind(s).is_ok_and(|k| matches!(&self.w.lines[0].key, Key::Price { kind, .. } if *kind == k))) && self.w.flows.is_empty() && self.w.lines[self.prices()[0]].lv.len() == 1;
        let charge = c.verb == "charge" && (every || coins.len() > 1 || pps.iter().any(|p| p.prep == "for" && !number_in(&p.np)) || c.to.is_some());
        let joins = c.verb == "cost" && c.to.as_ref().is_some_and(|v| ["join", "enter", "start", "sign up", "register"].contains(&v.verb.as_str()) && !numbered(v));
        if !(plus || first || going || later || charge || joins || coins.len() > 1 && every) || c.verb == "take" && !plus { return Ok(false) }
        if !t.plain() && t.per.is_none() || t.dur.is_some() || !t.clock.is_empty() || t.all || t.joint || t.each || c.adj.is_some() || c.to.as_ref().is_some_and(|v| numbered(v)) { return no("a price of two parts was not understood") }
        if coins.len() > 1 && !every && !first { return no("which part of the price is for what was not understood") }
        let mut tar = if going { self.w.tariff.clone().unwrap_or_default() } else { if self.w.tariff.is_some() || !self.w.flows.is_empty() { return no("two prices of two parts were not understood") } Tariff::default() };
        if !going {
            if let Some(s) = &c.subj {
                if self.b.person(&s.noun) || !s.name.is_empty() || !s.pron.is_empty() { tar.who = self.who(Some(s))? } else { tar.thing = self.kind(s)? }
            }
            if later {
                let i = self.prices()[0];
                tar.fixed.push(self.level(i, false));
            }
        }
        let mut coins = coins;
        // "a day" was read as how often this happens
        if let (Some(p), [n]) = (t.per.take(), coins.as_mut_slice()) { if n.per == Per::No { let Some(u) = self.b.unit("minute").first().cloned() else { return Ok(false) }; n.per = Per::Of(Box::new(Np { amt: Amt::Unit(p, u), known: true, ..Np::default() })) } else { return no("a price of two parts was not understood") } }
        for (k, n) in coins.iter().enumerate() {
            let own = n.post.iter().find(|p| p.prep == "for").map(|p| p.np.clone()).or_else(|| if k + 1 == coins.len() { pps.iter().position(|p| p.prep == "for").map(|i| pps.remove(i).np) } else { None });
            if !self.part_of_tariff(n, &mut tar, own.as_ref())? { return no("a price of two parts was not understood") }
        }
        while let Some(i) = pps.iter().position(|p| p.prep == "plus") {
            let p = pps.remove(i).np;
            let Some(n) = self.coin_of(&p) else { return no("what comes on top was not understood") };
            let own = n.post.iter().find(|p| p.prep == "for").map(|p| p.np.clone()).or_else(|| pps.iter().position(|p| p.prep == "for").map(|i| pps.remove(i).np));
            if !self.part_of_tariff(&n, &mut tar, own.as_ref())? { return no("a price of two parts was not understood") }
        }
        self.silent(pps, t)?;
        // "A ticket costs 45 dollars plus a fee of 3 dollars per ticket": both are for one ticket
        if let (Some((v, k, d, _)), [f]) = (&tar.rate, tar.fixed.as_slice()) { if d.is_empty() && !k.noun.is_empty() && self.covers(k, &tar.thing) {
            let one = self.plus(v, f, 1)?;
            let x = self.worth_of(&Q { v: Val::num(int(1)), kind: tar.thing.clone() })?;
            if let Some(i) = self.price(&tar.thing.clone(), &Dims::new(), false)? { self.w.lines[i].told[0] = true }
            return self.equal(&x, &one).map(|_| true);
        } }
        self.w.kind = None;
        self.w.tariff = Some(tar);
        Ok(true)
    }
    /// How many hours, miles or guests: from the question, or the one that the story tells
    fn units_used(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<Val> {
        let c = self.c;
        let Some((_, k, d, size)) = self.w.tariff.clone().and_then(|x| x.rate) else { return open("what each of them costs was not said") };
        let fits = |r: &mut Self, n: &Np| -> R<Option<Val>> {
            if n.amt == Amt::No { return Ok(None) }
            let n = Np { of: None, ..n.clone() };
            if !matches!(n.amt, Amt::Num(_) | Amt::Unit(..)) || n.more != 0 || n.per != Per::No { return Ok(None) }
            if let (Amt::Unit(x, u), false) = (&n.amt, d.is_empty()) { if u.dims == d { r.w.heard.push(x.clone()); return Ok(Some(r.told_var("how much is used", &Val::of(x * &u.size, d.clone()))?)) } return Ok(None) }
            if let (Amt::Num(x), true) = (&n.amt, d.is_empty() && !n.noun.is_empty()) { let m = r.kind(&Np { marks: n.marks.iter().filter(|m| !MORE.contains(&m.as_str())).cloned().collect(), amt: Amt::No, ..n.clone() })?; if r.covers(&k, &m) || r.covers(&m, &k) { r.w.heard.push(x.clone()); return Ok(Some(r.told_var(&show(&k, true), &Val::num(x.clone()))?)) } }
            Ok(None)
        };
        let mut all = vec![];
        if let Some(v) = t.dur.take() { if v.dims == d { all.push(self.told_var("how long it is used", &v)?) } else { return no("this is paid for something else") } }
        // "in the first year"
        if let Some(i) = pps.iter().position(|p| p.prep == "in" && p.np.nth == Some(1) && p.np.noun == "year") { if d == dim("year") { pps.remove(i); all.push(Val::of(int(1), d.clone())) } }
        let mut keep = vec![];
        for p in std::mem::take(pps) { let of = p.np.of.clone().filter(|_| p.np.amt == Amt::No); match fits(self, of.as_deref().unwrap_or(&p.np))? { Some(v) if ["for", "with", "in", "after"].contains(&p.prep.as_str()) => all.push(v), _ => keep.push(p) } }
        *pps = keep;
        for n in c.objs.iter().chain(&c.subj).filter(|n| !asks(n)) {
            let mut inner: Vec<&Np> = vec![n];
            inner.extend(n.of.as_deref());
            inner.extend(n.post.iter().map(|p| &p.np));
            for n in inner { if let Some(v) = fits(self, n)? { all.push(v) } }
        }
        if all.is_empty() {
            // Told before
            if d.is_empty() {
                for i in self.stocks(None, &k, Some(&Dims::new())) { if self.w.lines[i].told.contains(&true) { all.push(self.level(i, false)) } }
                for f in self.w.flows.clone() { if !["buy", "sell"].contains(&f.event.as_str()) { for s in &f.slots { if self.covers(&k, &s.2) && !all.contains(&s.1) { all.push(s.1.clone()) } } } }
            } else {
                let who = self.w.tariff.as_ref().map(|x| x.who.clone()).unwrap_or_default();
                for f in self.w.flows.clone() {
                    let s: Vec<Val> = f.slots.iter().filter(|s| s.1.dims == d).map(|s| s.1.clone()).collect();
                    // The hours of somebody else
                    if !s.is_empty() && !who.is_empty() && !f.who.is_empty() && f.who != who && ["work", "clean", "repair", "babysit", "tutor", "teach"].contains(&f.verb.as_str()) { return open("how long this one works was not said") }
                    if f.habit && !s.is_empty() { return no("how often this is was not understood") }
                    all.extend(s);
                }
                if all.is_empty() {
                    let v: Vec<Val> = self.w.told.iter().filter(|v| v.dims == d).cloned().collect();
                    let mut v: Vec<Val> = v.into_iter().filter(|v| v.p.constant().is_some_and(|x| x != size)).collect();
                    v.dedup();
                    if let [v] = v.as_slice() { all.push(self.told_var("how much is used", v)?) }
                }
            }
        }
        match all.as_slice() { [v] => Ok(v.clone()), [] => open("for how many or how long this is was not said"), _ => no("which of the amounts counts here is open") }
    }
    fn tariff_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let Some(tar) = self.w.tariff.clone() else { return Ok(false) };
        if c.wh != Wh::Amount || t.per.is_some() || !t.clock.is_empty() || t.first || t.left || t.each { return no("what is asked about this price was not understood") }
        let Some(o) = c.objs.iter().chain(&c.subj).find(|o| asks(o)).cloned() else { return no("what is asked about this price was not understood") };
        let Some((rate, k, d, size)) = tar.rate.clone() else { return open("what each of them costs was not said") };
        if o.more != 0 || o.per != Per::No || c.adj.is_some() { return no("what is asked about this price was not understood") }
        let cost = |n: Val| -> R<Val> {
            let mut v = rate.mul(&n);
            for f in &tar.fixed { v = Val { p: v.p.add(&f.p, &int(1)), ..v } }
            // The first one has its own price, and the others are one less
            if let Some(f) = &tar.first { v = Val { p: v.p.add(&f.p, &int(1)).add(&rate.times(&size).p, &int(-1)), ..v } }
            Ok(v)
        };
        // A begun hour is another question
        let whole = |r: &Self, n: &Val| tar.first.is_none() || r.known(n).or(n.p.constant()).is_none_or(|x| (&x / &size).is_int() && x >= size);
        let words = ["bill", "fare", "total", "price", "cost", "fee", "charge"];
        let money = o.noun.is_empty() && matches!(&o.amt, Amt::Ask) && !o.many || self.b.flag(&o.noun, "money") || matches!(&o.amt, Amt::AskUnit(u) if u.dims == dim("money"));
        if money && (["cost", "charge", "pay", "owe", "get", "earn", "take", "make"].contains(&c.verb.as_str()) || c.verb == "be" && c.objs.iter().chain(&c.subj).any(|n| !asks(n) && (words.contains(&n.noun.as_str()) || ["it", "that"].contains(&n.pron.as_str())))) {
            let n = self.units_used(pps, t)?;
            if !whole(self, &n) { return no("how a part of the last hour is paid was not said") }
            for x in c.objs.iter().chain(&c.subj).filter(|x| !asks(x)) { if !x.pron.is_empty() && !["it", "that", "this"].contains(&x.pron.as_str()) || !x.name.is_empty() { self.who(Some(x))?; } }
            self.silent(pps, t)?;
            let v = cost(n)?;
            let v = self.with_extra(v);
            self.w.note("the question: what is paid once and what is paid for each of them together".into());
            let u = self.asked_unit();
            self.ask(v, u, Form::Number, "");
            return Ok(true);
        }
        // "The bill was 205. How many hours did he work?"
        let counted = if d.is_empty() { !o.noun.is_empty() && { let m = self.kind(&Np { marks: o.marks.iter().filter(|m| !MORE.contains(&m.as_str())).cloned().collect(), ..o.clone() })?; self.covers(&k, &m) || self.covers(&m, &k) } } else { matches!(&o.amt, Amt::AskUnit(u) if u.dims == d) };
        if !counted { return no("what is asked about this price was not understood") }
        let mut paid: Vec<Val> = self.w.bill.iter().cloned().collect();
        for f in &self.w.flows { if ["spend", "earn", "gain"].contains(&f.event.as_str()) { paid.extend(f.slots.iter().filter(|s| s.1.dims == dim("money")).map(|s| s.1.clone())) } }
        if self.w.flows.iter().any(|f| f.event == "tender") { return no("which amount was paid was not understood") }
        for p in std::mem::take(pps) { if coin(&p.np) && ["for", "with"].contains(&p.prep.as_str()) { let q = self.qty(&p.np)?; paid.push(self.told_var("what is paid", &q.v)?) } else { pps.push(p) } }
        let [all] = paid.as_slice() else { return open("how much was paid in all was not said") };
        self.silent(pps, t)?;
        let n = self.unknown(if d.is_empty() { &k.noun } else { "how much is used" }, &d);
        let v = cost(n.clone())?;
        self.equal(&v, all)?;
        // With a price of its own for the first one only whole ones are counted
        if tar.first.is_some() && !d.is_empty() { let x = self.whole("how many are paid"); self.equal(&n, &Val { p: x.p.mul(&crate::solve::Poly::num(size)), dims: d })?; }
        self.w.note("the question: how many of them this money is for".into());
        let u = self.asked_unit();
        self.ask(n, u, Form::Number, &k.noun);
        Ok(true)
    }
}
