//! Work that is paid by the hour: so much an hour, so many hours a day, so many days. Days and weeks are only counted in the
//! unit in which the hours were told, because how many days a week of work has is not said.
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::words::{dim, join};
use crate::world::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wages {
    pub who: Vec<usize>,
    /// Money for one minute
    pub rate: Option<Val>,
    /// So long in all, or in each day or week of so many minutes
    pub hours: Option<(Val, Option<quod_num::Rat>)>,
    pub paid: Option<Val>,
    /// "On Monday"
    pub day: Vec<String>,
}
fn time(n: &Np) -> bool {
    matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("time")) && n.noun.is_empty() && n.of.is_none() && n.more == 0 && !n.other && n.nth.is_none() && n.and.is_empty()
}
fn money(n: &Np) -> bool {
    matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("money")) && n.noun.is_empty() && n.of.is_none() && n.more == 0 && !n.other && n.and.is_empty() && n.post.is_empty()
}
fn hour(p: &Per) -> bool {
    matches!(p, Per::Of(p) if matches!(&p.amt, Amt::Unit(x, u) if u.name == "hour" && x.is_one()))
}
const EARN: [&str; 6] = ["earn", "make", "get", "charge", "receive", "tutor"];
impl Reader<'_> {
    fn days(&self, t: &When) -> Vec<String> {
        t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).cloned().collect()
    }
    pub fn wages(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let going = self.w.wages.is_some();
        let bad = || if going { no("what this says beside the work was not understood") } else { Ok(false) };
        if !going && (c.wh != Wh::No || !self.w.lines.is_empty() || !self.w.flows.is_empty()) { return Ok(false) }
        if c.not || t.each || t.left || t.first || t.joint || !t.clock.is_empty() || c.adj.is_some() || c.to.is_some() || c.passive { return bad() }
        if c.wh != Wh::No { return self.wages_asked(pps, t) }
        if !c.modal.is_empty() { return bad() }
        let Some(s) = &c.subj else { return bad() };
        let one = !s.many && s.amt == Amt::No && s.and.is_empty() && (self.b.person(&s.noun) || !s.name.is_empty() || ["i", "he", "she", "you"].contains(&s.pron.as_str()));
        if !one { return bad() }
        let mut w = self.w.wages.clone().unwrap_or_default();
        // "this week" says when
        let objs: Vec<&Np> = c.objs.iter().filter(|o| !(o.det == "this" && ["day", "week", "month", "morning"].contains(&o.noun.as_str()) && o.amt == Amt::No)).collect();
        let shift = |n: &Np| n.noun == "shift" || n.noun == "day" && n.det == "a";
        let mut heard = vec![];
        let note;
        let mut new = w.clone();
        let start = |r: &mut Self| if going { true } else { r.pick(2) == 1 };
        if EARN.contains(&c.verb.as_str()) || c.verb == "work" && objs.is_empty() && pps.iter().any(|p| p.prep == "for" && money(&p.np)) {
            // "15 euros an hour", "for 15 euros an hour"
            let near = pps.iter().position(|p| p.prep == "for" && money(&p.np));
            let o = match (objs.as_slice(), near) { ([], Some(i)) => pps[i].np.clone(), ([o, ..], None) => (*o).clone(), _ => return bad() };
            let bare = matches!(o.amt, Amt::Num(_)) && o.noun.is_empty() && c.verb == "earn" && hour(&o.per) && o.more == 0 && o.of.is_none();
            if !money(&o) && !bare { return bad() }
            let (Amt::Unit(x, _) | Amt::Num(x)) = &o.amt else { return bad() };
            let v = match &o.amt { Amt::Unit(x, u) => { self.money(&u.name)?; Val::of(x * &u.size, dim("money")) } _ => Val::of(x.clone(), dim("money")) };
            if hour(&o.per) && t.plain() || o.per == Per::No && t.per.take() == Some(crate::lex::int(60)) && t.plain() {
                if w.rate.is_some() || objs.len() > 1 { return bad() }
                if !start(self) { return Ok(false) }
                note = format!("{} an hour", self.number(&v));
                new.rate = Some(Val { p: v.times(&quod_num::Rat::frac(1, 60)).p, dims: join(&dim("money"), &dim("time"), -1) });
            } else if o.per == Per::No && c.verb == "earn" {
                // "earned 88 dollars for an 8 hour shift", "in 8 hours"
                let d = match pps.iter().position(|p| p.prep == "for" && (p.np.size.is_some() && shift(&p.np))) {
                    Some(i) => { let (x, u) = pps[i].np.size.clone().unwrap(); pps.remove(i); heard.push(x.clone()); (u.dims == dim("time")).then(|| Val::of(&x * &u.size, u.dims)) }
                    None => t.dur.take(),
                };
                let Some(d) = d.filter(|d| d.dims == dim("time")) else { return bad() };
                if w.paid.is_some() || w.hours.is_some() || w.rate.is_some() || objs.len() > 1 || !t.plain() { return bad() }
                if !start(self) { return Ok(false) }
                note = format!("{} for {}", self.number(&v), self.number(&d));
                new.paid = Some(v);
                new.hours = Some((d, None));
            } else { return bad() }
            heard.push(x.clone());
            if let Some(i) = near { pps.remove(i); }
        } else if c.verb == "work" {
            if w.hours.is_some() { return bad() }
            match objs.as_slice() {
                // "works 8 hours a day"
                [o] if time(o) && o.post.is_empty() => {
                    let Amt::Unit(x, u) = &o.amt else { return bad() };
                    let v = Val::of(x * &u.size, u.dims.clone());
                    let per = match &o.per { Per::No => t.per.take(), Per::Of(p) => match &p.amt { Amt::Unit(x, u) if u.dims == dim("time") => Some(x * &u.size), _ => return bad() }, Per::Each => return bad() };
                    if !t.plain() { return bad() }
                    if !start(self) { return Ok(false) }
                    note = format!("{} of work{}", self.number(&v), if per.is_some() { " each time" } else { "" });
                    heard.push(x.clone());
                    new.hours = Some((v, per));
                }
                [] if t.dur.as_ref().is_some_and(|d| d.dims == dim("time")) => {
                    let (v, per) = (t.dur.take().unwrap(), t.per.take());
                    if !start(self) { return Ok(false) }
                    note = format!("{} of work{}", self.number(&v), if per.is_some() { " each time" } else { "" });
                    new.hours = Some((v, per));
                }
                // "worked 4 shifts of 9 hours"
                [o] if shift(o) => {
                    let (Amt::Num(n), Some(l), true) = (&o.amt, o.of.as_deref().filter(|l| time(l)), t.plain() && o.per == Per::No && o.post.is_empty() && o.marks.is_empty()) else { return bad() };
                    let Amt::Unit(x, u) = &l.amt else { return bad() };
                    if !start(self) { return Ok(false) }
                    heard.extend([n.clone(), x.clone()]);
                    note = format!("{n} shifts of {}", self.number(&Val::of(x * &u.size, u.dims.clone())));
                    let (a, b) = (self.told_var("shifts", &Val::num(n.clone()))?, self.told_var("how long one shift is", &Val::of(x * &u.size, u.dims.clone()))?);
                    new.hours = Some((a.mul(&b), None));
                }
                _ => return bad(),
            }
        } else { return bad() }
        let who = self.who(Some(s))?;
        if going && !w.who.is_empty() && who != w.who { return bad() }
        w = new;
        w.who = who;
        self.silent(pps, t)?;
        self.w.heard.extend(heard);
        let day = self.days(t);
        if !day.is_empty() && !w.day.is_empty() && day != w.day { return bad() }
        w.day.extend(day);
        for (x, name) in [(&mut w.rate, "the pay for one minute"), (&mut w.paid, "the pay")] { if let Some(v) = x { *v = self.told_var(name, v)? } }
        if let Some((v, p)) = &w.hours { w.hours = Some((self.told_var("the time of work", v)?, p.clone())) }
        self.w.note(note);
        self.w.wages = Some(w);
        Ok(true)
    }
    fn wages_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let w = self.w.wages.clone().unwrap();
        let bad = || no("what is asked about this work was not understood");
        if c.wh != Wh::Amount || !c.modal.is_empty() && c.modal != "will" { return bad() }
        let Some(o) = c.objs.iter().chain(&c.subj).find(|o| asks(o)) else { return bad() };
        let rest: Vec<&Np> = c.objs.iter().filter(|x| !asks(x)).collect();
        if o.more != 0 || o.per != Per::No || rest.iter().any(|x| number_in(x)) { return bad() }
        let hours = matches!(&o.amt, Amt::AskUnit(u) if u.name == "hour") && o.of.is_none();
        let pay = o.noun.is_empty() && matches!(o.amt, Amt::Ask) || self.b.flag(&o.noun, "money") || matches!(&o.amt, Amt::AskUnit(u) if u.dims == dim("money"));
        // "a week", "in a week": the time for which the hours were told
        let named = |n: &Np| -> Option<quod_num::Rat> { if n.amt == Amt::No && ["a", "each", "one"].contains(&n.det.as_str()) && n.marks.is_empty() { crate::words::book().unit(&n.noun).first().filter(|u| u.dims == dim("time")).map(|u| u.size.clone()) } else { None } };
        let mut span: Option<(quod_num::Rat, quod_num::Rat)> = t.per.take().map(|p| (crate::lex::int(1), p));
        for x in &rest { let Some(p) = named(x) else { return bad() }; if span.is_some() { return bad() } span = Some((crate::lex::int(1), p)) }
        if let Some(i) = pps.iter().position(|p| ["in", "for", "per"].contains(&p.prep.as_str()) && named(&p.np).is_some()) { if span.is_some() { return bad() } span = named(&pps.remove(i).np).map(|p| (crate::lex::int(1), p)) }
        // "a week" can also have come as a tag of the time
        if let Some(d) = t.dur.take() {
            let Some(Np { amt: Amt::Unit(x, u), .. }) = c.pps.iter().map(|p| &p.np).find(|n| time(n)) else { return bad() };
            if span.is_some() || d.dims != dim("time") { return bad() }
            span = Some((x.clone(), u.size.clone()));
            self.w.heard.push(x.clone());
        }
        let day = self.days(t);
        if !day.is_empty() && day != w.day { return no("for this day nothing was said") }
        pps.retain(|p| !(p.prep == "before" && p.np.noun == "tax" && !number_in(&p.np)));
        if !pps.is_empty() || !t.plain() { return bad() }
        if let Some(s) = &c.subj { if !asks(s) && self.who(Some(s))? != w.who { return bad() } }
        let hour = Some(crate::lex::int(60));
        if hours && c.verb == "work" {
            let Some((v, per)) = &w.hours else { return bad() };
            let v = match (per, &span) { (None, None) => v.clone(), (Some(p), Some((n, q))) if p == q => { let n = self.told_var("how often", &Val::num(n.clone()))?; v.mul(&n) } _ => return bad() };
            self.w.note("the question: the time of work".into());
            let u = self.asked_unit();
            self.ask(v, u, Form::Number, "");
            return Ok(true);
        }
        if !pay || !EARN.contains(&c.verb.as_str()) && c.verb != "pay" { return bad() }
        // "How much does she earn per hour?"
        if let (Some(p), Some((h, None)), Some((n, q))) = (&w.paid, &w.hours, &span) {
            if Some(q.clone()) != hour || !n.is_one() { return bad() }
            let v = self.ratio(p, h)?;
            self.w.note("the question: the pay divided by the hours".into());
            self.ask(Val { p: v.times(q).p, dims: dim("money") }, None, Form::Number, "");
            return Ok(true);
        }
        let Some(rate) = &w.rate else { return bad() };
        let v = match (&w.hours, &span) {
            (Some((h, None)), None) => rate.mul(h),
            (Some((h, Some(p))), Some((n, q))) if p == q => { let n = self.told_var("how often", &Val::num(n.clone()))?; rate.mul(h).mul(&n) }
            (None, Some((n, q))) => { let d = self.told_var("the time of work", &Val::of(n * q, dim("time")))?; if *q > crate::lex::int(60) { return bad() } rate.mul(&d) }
            _ => return no("how many hours of work that is was not said"),
        };
        self.w.note("the question: the pay for all these hours".into());
        self.ask(v, None, Form::Number, "");
        Ok(true)
    }
}
