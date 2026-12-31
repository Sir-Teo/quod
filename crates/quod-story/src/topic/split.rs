//! A bill that several people share: what one of them pays.
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;

impl Reader<'_> {
    pub fn split_bill(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let coin = |n: &Np| matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("money")) && n.more == 0 && n.per == Per::No && !n.other && n.and.is_empty() && n.rel.is_empty();
        let bill = |r: &Self, n: &Np| n.noun == "bill" || r.b.flag(&n.noun, "price") && ["the", "a"].contains(&n.det.as_str()) || ["cost", "rent"].contains(&n.noun.as_str());
        let group = |n: &Np| matches!(&n.amt, Amt::Num(x) if x.is_int() && *x > crate::lex::int(1)) && !n.other && n.more == 0 && n.post.is_empty() && n.rel.is_empty() && n.of.as_ref().is_none_or(|o| ["us", "them"].contains(&o.pron.as_str()));
        let share = ["share", "split", "divide"].contains(&c.verb.as_str());
        match self.w.party.clone() {
            None => {
                if c.wh != Wh::No || c.not || !t.plain() || !self.w.lines.is_empty() || !self.w.flows.is_empty() || !c.modal.is_empty() || c.passive || c.adj.is_some() || t.each { return Ok(false) }
                let (Some(s), [o]) = (&c.subj, c.objs.as_slice()) else { return Ok(false) };
                if !group(s) || !(s.noun.is_empty() && s.of.is_some() || self.b.person(&s.noun)) { return Ok(false) }
                // "share a bill of 147 euros equally", "pay 40 euros for a pizza meal"
                let sum = if coin(o) && o.noun.is_empty() && o.of.is_none() { o.clone() } else if let (true, Some(m)) = (bill(self, o) && o.amt == Amt::No, o.of.as_deref().filter(|m| coin(m) && m.noun.is_empty())) { m.clone() } else if let (true, Some((x, u))) = (bill(self, o) && o.amt == Amt::No, o.size.clone().filter(|z| z.1.dims == dim("money"))) { Np { amt: Amt::Unit(x, u), ..Np::default() } } else { return Ok(false) };
                if !(share && t.even || c.verb == "pay" && !t.joint) || pps.iter().any(|p| number_in(&p.np)) { return Ok(false) }
                if self.pick(2) == 0 { return Ok(false) }
                let (Amt::Num(n), Amt::Unit(x, u)) = (&s.amt, &sum.amt) else { return Ok(false) };
                self.silent(pps, t)?;
                self.money(&u.name)?;
                self.w.heard.extend([n.clone(), x.clone()]);
                let all = Val::of(x * &u.size, u.dims.clone());
                self.w.note(format!("{} for {n} people{}", self.number(&all), if share { ", in equal parts" } else { "" }));
                let (v, k) = (self.told_var("the bill", &all)?, self.told_var("people", &Val::num(n.clone()))?);
                self.w.party = Some((v, k, share));
                Ok(true)
            }
            Some((v, n, even)) => {
                let bad = || no("what this says beside the bill was not understood");
                if c.not || !t.plain() || t.first || t.left || t.joint || c.adj.is_some() || c.to.is_some() { return bad() }
                if c.wh == Wh::No {
                    // "... and split the bill equally"
                    if even || !share || !t.even || c.objs.iter().any(|o| coin(o) || o.many || o.amt != Amt::No || !(bill(self, o) || o.pron == "it")) || !pps.is_empty() { return bad() }
                    if let Some(Np { amt: Amt::Num(x), .. }) = &c.subj { if !c.short && n.p.constant().or(self.known(&n)) != Some(x.clone()) { return bad() } self.w.heard.push(x.clone()) }
                    self.w.note("everybody pays the same".into());
                    self.w.party = Some((v, n, true));
                    return Ok(true);
                }
                let one = c.subj.as_ref().is_some_and(|s| (!s.many || s.det == "each") && s.amt == Amt::No && !["it", "they", "we"].contains(&s.pron.as_str()) && (s.det == "each" || s.pron == "i" || s.det == "one") && s.of.as_ref().is_none_or(|o| !number_in(o)));
                let each = t.each && c.subj.as_ref().is_some_and(|s| ["they", "we"].contains(&s.pron.as_str()));
                if c.wh != Wh::Amount || !even || !(one || each) || c.verb != "pay" && c.verb != "owe" || !pps.is_empty() || c.objs.len() != 1 || !asks(&c.objs[0]) || !c.objs[0].noun.is_empty() && !self.b.flag(&c.objs[0].noun, "money") || c.objs[0].more != 0 { return bad() }
                let x = self.unknown("what each of them pays", &v.dims);
                self.equal(&x.mul(&n), &v)?;
                self.w.note("the question: the bill divided by all of them".into());
                let u = self.asked_unit();
                self.ask(x, u, Form::Number, "");
                Ok(true)
            }
        }
    }
}
