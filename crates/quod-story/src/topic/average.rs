//! An average that is told: all of them together are as many times the average as there are of them.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Mean {
    pub count: i64,
    pub what: String,
    pub dims: Dims,
    /// What all of them make together
    pub all: Option<Val>,
    /// How many are told, and what they make
    pub known: i64,
    pub part: Vec<Val>,
}
impl Reader<'_> {
    pub fn average(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not || !t.plain() || !c.modal.is_empty() { return Ok(false) }
        let some = |n: &Np| match &n.amt { Amt::Num(x) => x.to_i64().filter(|x| (2..40).contains(x)), _ => None };
        let Some(mut m) = self.w.average.clone() else {
            if c.wh != Wh::No || c.verb != "be" || !self.w.lines.is_empty() || !self.w.flows.is_empty() { return Ok(false) }
            let (Some(s), [o]) = (&c.subj, c.objs.as_slice()) else { return Ok(false) };
            if !matches!(o.amt, Amt::Num(_) | Amt::Unit(..)) || !o.noun.is_empty() || o.of.is_some() || o.more != 0 || o.per != Per::No || !o.and.is_empty() { return Ok(false) }
            // "The average of four test marks is 12", "Kate's average over four tests is 80"
            let mean = self.b.flag(&s.noun, "mean") && s.amt == Amt::No;
            let old = c.adj.as_ref().is_some_and(|a| a.word == "old" && a.deg == Deg::Plain && a.by == Amt::No);
            let (n, what) = if mean && c.adj.is_none() {
                let over = s.of.as_deref().cloned().or_else(|| s.post.iter().find(|p| ["over", "in", "of", "for", "from"].contains(&p.prep.as_str())).map(|p| p.np.clone())).or_else(|| pps.iter().position(|p| ["over", "in", "for", "from"].contains(&p.prep.as_str())).map(|i| pps.remove(i).np));
                let Some(over) = over else { return Ok(false) };
                if over.of.is_some() || !over.post.is_empty() || !over.rel.is_empty() || over.noun.is_empty() { return Ok(false) }
                (over.clone(), over.noun)
            } else if (t.mean || pps.iter().any(|p| p.prep == "on" && self.b.flag(&p.np.noun, "mean"))) && old && s.of.is_none() && self.b.person(&s.noun) {
                pps.retain(|p| !(p.prep == "on" && self.b.flag(&p.np.noun, "mean")));
                (s.clone(), s.noun.clone())
            } else { return Ok(false) };
            let Some(k) = some(&n) else { return Ok(false) };
            let v = match &o.amt { Amt::Num(x) if !old => { self.w.heard.push(x.clone()); Val::num(x.clone()) } _ => self.qty(o)?.v };
            if old && v.dims != dim("year") { return Ok(false) }
            self.silent(pps, t)?;
            self.w.heard.push(int(k));
            let count = self.told_var("how many there are", &Val::num(int(k)))?;
            let v = self.told_var("the average", &v)?;
            self.w.note(format!("the average of {k} is {}: together they make {k} times as much", self.number(&v)));
            self.w.average = Some(Mean { count: k, what, dims: v.dims.clone(), all: Some(count.mul(&v)), known: 0, part: vec![] });
            t.mean = false;
            return Ok(true);
        };
        let bad = || no("what this says beside the average was not understood");
        if t.mean || c.adj.as_ref().is_some_and(|a| a.word != "old" || a.deg != Deg::Plain) { return bad() }
        if c.wh != Wh::No {
            // "What is the fourth mark?", "How old is the third?", "What did she get in the fourth test?"
            if c.wh != Wh::Amount || !["be", "get", "have", "score"].contains(&c.verb.as_str()) || c.to.is_some() || t.joint { return bad() }
            let mut which: Vec<Np> = c.objs.iter().chain(&c.subj).filter(|n| !(asks(n) && n.noun.is_empty())).cloned().collect();
            if let Some(i) = pps.iter().position(|p| ["in", "on"].contains(&p.prep.as_str())) { which.push(pps.remove(i).np) }
            which.retain(|n| n.pron.is_empty() && n.name.is_empty());
            let [n] = which.as_slice() else { return bad() };
            if n.many || n.amt != Amt::No || n.of.is_some() || !n.marks.is_empty() || !(n.noun.is_empty() || n.noun == m.what) { return bad() }
            let last = n.nth == Some(m.count) || n.nth == Some(-1) || n.other && m.known > 0;
            if !last || !pps.is_empty() { return bad() }
            if m.known != m.count - 1 { return open("not all the others were said") }
            let part = self.sum(&m.part)?;
            let v = self.plus(m.all.as_ref().unwrap(), &part, -1)?;
            self.w.note("the question: what is missing to all of them together".into());
            let u = self.asked_unit();
            self.ask(v, u, Form::Number, "");
            return Ok(true);
        }
        // "The first three marks are 10, 11 and 13", "Two of them are 22 together", "She got 75, 82 and 78 in the first three"
        if !["be", "get", "have", "score"].contains(&c.verb.as_str()) || m.known > 0 { return bad() }
        let mut nums: Vec<Np> = vec![];
        let mut count: Option<i64> = None;
        for o in &c.objs {
            let v = if o.and.is_empty() { vec![o.clone()] } else { o.and.clone() };
            if !v.iter().all(|x| matches!(x.amt, Amt::Num(_) | Amt::Unit(..)) && x.noun.is_empty() && x.of.is_none() && x.more == 0 && x.per == Per::No && x.post.is_empty()) || !nums.is_empty() { return bad() }
            nums = v;
        }
        let of = |r: &Self, n: &Np| -> Option<i64> { if (n.noun.is_empty() || n.noun == m.what) && n.of.as_ref().is_none_or(|o| o.pron == "them" || o.noun == m.what && !number_in(o)) && n.post.is_empty() && n.rel.is_empty() && !n.other { let _ = r; some(n).or(match &n.amt { Amt::Num(x) => x.to_i64().filter(|x| *x == 1), _ => None }) } else { None } };
        if let Some(s) = &c.subj { if s.pron.is_empty() && s.name.is_empty() { count = of(self, s); if count.is_none() { return bad() } } }
        if let Some(i) = pps.iter().position(|p| p.prep == "in" && of(self, &p.np).is_some()) { if count.is_some() { return bad() } count = of(self, &pps.remove(i).np) }
        let (Some(k), false) = (count, nums.is_empty()) else { return bad() };
        // Each of them, or all of these together
        if !(nums.len() as i64 == k && !(t.joint && k > 1) || nums.len() == 1 && t.joint) || k >= m.count { return bad() }
        self.silent(pps, t)?;
        self.w.heard.push(int(k));
        for n in &nums {
            let (Amt::Num(x) | Amt::Unit(x, _)) = &n.amt else { return bad() };
            self.w.heard.push(x.clone());
            let v = match &n.amt { Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ if m.dims.is_empty() || m.dims == dim("year") => Val::of(x.clone(), m.dims.clone()), _ => return bad() };
            if v.dims != m.dims { return bad() }
            self.w.note(format!("{} is known", self.number(&v)));
            let v = self.told_var("one part of it", &v)?;
            m.part.push(v);
        }
        m.known = k;
        self.w.average = Some(m);
        Ok(true)
    }
}
