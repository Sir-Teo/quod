//! Something rises or falls by an amount or a share, or to a value.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::order::Phase;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;

impl Reader<'_> {
    /// Something rises or falls by an amount or a share, or to a value
    #[allow(clippy::too_many_arguments)]
    pub fn vary(&mut self, what: Option<Np>, by: Option<Np>, to: Option<Np>, up: bool, only: Option<String>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        if self.c.wh == Wh::Amount && by.as_ref().is_some_and(|b| b.amt == Amt::AskPart(true)) && to.is_none() { return self.by_percent(what.as_ref(), up, pps, t) }
        if self.c.wh != Wh::No { return no("what is asked about the change was not understood") }
        let Some(s) = what else { return no("what changes was not said") };
        if let (None, Some(b), Some(i)) = (&by, &to, pps.iter().position(|p| p.prep == "from")) {
            // "The club grew from 20 to 30 members"
            let a = pps.remove(i).np;
            if !matches!((&a.amt, &b.amt), (Amt::Num(_), Amt::Num(_)) | (Amt::Unit(..), Amt::Unit(..))) || a.of.is_some() || b.of.is_some() || a.more != 0 || !t.plain() || !a.noun.is_empty() && a.noun != b.noun { return no("from where to where was not understood") }
            let e = self.who(Some(&s))?;
            self.silent(pps, t)?;
            let q = self.qty(b)?;
            let first = self.qty(&Np { noun: b.noun.clone(), marks: b.marks.clone(), ..a })?;
            if q.v.dims != first.v.dims { return no("these do not measure the same") }
            let i = self.start(e.first().copied(), &q.kind, &q.v.dims);
            let l = self.level(i, false);
            self.w.note(format!("{}: first {}, then {}", self.line_name(i), self.number(&first.v), self.number(&q.v)));
            self.equal(&l, &first.v)?;
            let x = &mut self.w.lines[i];
            x.told[0] = true;
            x.lv.push(q.v);
            x.told.push(true);
            x.changed = true;
            return Ok(());
        }
        if by.is_none() && to.is_none() { return no("by how much was not said") }
        // "It grows 3 cm every week"
        let every = match (&t.per, t.yearly) { (Some(p), false) => Some(Val::of(p.clone(), dim("time"))), (None, true) => Some(Val::of(int(1), dim("year"))), (None, false) => match by.as_ref().map(|b| &b.per) { Some(p @ Per::Of(_)) => self.per_unit(p)?.filter(|x| x.1 == dim("time") || x.1 == dim("year")).map(|x| Val::of(x.0, x.1)), _ => None }, _ => return no("a change that goes on was not understood") };
        if let Some(every) = every {
            let (Some(b), None) = (&by, &to) else { return no("a change that goes on was not understood") };
            if t.dur.is_some() || !t.clock.is_empty() || t.each || t.joint || t.first || t.left || self.w.shift.is_some() || self.c.not || !self.c.modal.is_empty() || b.more != 0 || !matches!(b.amt, Amt::Unit(..)) || b.of.is_some() || s.amt != Amt::No { return no("a change that goes on was not understood") }
            let all: Vec<usize> = (0..self.w.lines.len()).filter(|i| self.w.lines[*i].told[0] && match &self.w.lines[*i].key { Key::Attr { of, what } => { let e = &self.w.ents[*of]; what != "age" && what != "speed" && (s.pron == "it" && !e.person || !s.noun.is_empty() && e.noun == s.noun || !s.name.is_empty() && e.name == s.name || s.pron == e.gender && e.person) } _ => false }).collect();
            let q = self.qty(&Np { per: Per::No, ..b.clone() })?;
            self.silent(pps, t)?;
            let fits: Vec<usize> = all.into_iter().filter(|i| self.w.lines[*i].lv[0].dims == q.v.dims).collect();
            let [i] = fits.as_slice() else { return open("the value before was not said") };
            if self.w.lines[*i].lv.len() != 1 || self.w.rises.iter().any(|r| r.0 == *i) { return no("a change that goes on was not understood") }
            self.w.note(format!("the {} {} by {} in {}", self.line_name(*i), if up { "rises" } else { "falls" }, self.number(&q.v), if every.dims == dim("year") { "one year".into() } else { crate::say::amount(&every.p.constant().unwrap(), &dim("time"), None, "") }));
            self.w.rises.push((*i, q.v.times(&int(if up { 1 } else { -1 })), every, false));
            return Ok(());
        }
        if !t.plain() || t.all || s.amt != Amt::No || s.det == "each" { return no("a change that goes on was not understood") }
        // Which quantity: the price, the length, the temperature that was told
        let attr = self.b.fact(&s.noun, "attr").or(self.b.flag(&s.noun, "price").then(|| "price".into()));
        // The temperature of the water is not that of the air
        if attr.is_some() && s.marks.iter().any(|m| !["new", "old", "whole", "total"].contains(&m.as_str())) { return no(format!("which {} this is was not understood", s.noun)) }
        let mut all: Vec<usize> = vec![];
        for (i, l) in self.w.lines.iter().enumerate() {
            let fits = match &l.key {
                Key::Price { kind, .. } => match &attr { Some(a) => a == "price", None => s.pron == "it" || s.pron.is_empty() && s.name.is_empty() && self.kind(&s).is_ok_and(|k| self.covers(&k, kind)) },
                Key::Attr { of, what } => match &attr {
                    Some(a) => a == what,
                    None => { let e = &self.w.ents[*of]; what != "age" && what != "speed" && (s.pron == "it" && !e.person || !s.noun.is_empty() && e.noun == s.noun || !s.name.is_empty() && e.name == s.name || s.pron == e.gender && e.person) }
                },
                Key::Stock { .. } => false,
            };
            if fits && only.as_ref().is_none_or(|o| matches!(&l.key, Key::Attr { what, .. } if what == o)) { all.push(i) }
        }
        self.silent(pps, t)?;
        if all.is_empty() { return if only.is_some() { no("no such quantity was told") } else { open("the value before was not said") } }
        let k = self.pick(all.len());
        let i = all[k];
        let now = self.level(i, false);
        let name = self.line_name(i);
        let sign = if up { 1 } else { -1 };
        // How the value after follows from the one before
        let turn = match &by {
            Some(b) if b.per != Per::No || b.more != 0 && !(b.another && matches!(b.amt, Amt::Part(_) | Amt::Unit(..))) || asks(b) => return no("by how much was not understood"),
            Some(b) => Some(match &b.amt {
                Amt::Part(r) => { if b.of.is_some() { return no("a share of what?") } (&int(1) + &(r * &int(sign)), None) }
                _ => (int(1), Some(self.qty(b)?.v)),
            }),
            None => None,
        };
        let end = match &to { Some(x) => Some(self.qty(x)?.v), None => None };
        let p = self.phase(i, t, true)?;
        self.w.note(format!("the {name} {}{}{}", if p == Phase::Before { "before that " } else { "" }, if up { "rises" } else { "falls" }, match (&by, &end) { (Some(b), _) => match &b.amt { Amt::Part(r) => format!(" by {} percent of what it was", r * &int(100)), _ => String::new() }, _ => String::new() }));
        let v = self.unknown(&format!("{name}, {}", if p == Phase::Before { "earlier" } else { "then" }), &now.dims);
        self.step(i, p, &t.tags, |r, old, back| {
            let (a, b) = if back { (&v, old) } else { (old, &v) };
            if let Some((times, more)) = &turn { let x = a.times(times); let x = match more { Some(m) => r.plus(&x, m, sign)?, None => x }; r.equal(b, &x)? }
            if let Some(n) = &end { r.equal(b, n)? }
            Ok(v)
        })?;
        if p == Phase::After { self.w.lines[i].past = self.w.past }
        self.w.lines[i].fell |= !up;
        Ok(())
    }
}
