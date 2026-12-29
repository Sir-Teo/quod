//! So much fits into one, and so much there is: how many are needed, or can be filled. The story may tell the two in any order
//! and say nothing else.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::solve::Whole;
use crate::world::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Fits {
    /// What holds so much, and how much of what
    pub each: Option<(Kind, Q0)>,
    pub all: Option<Q0>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Q0 { pub v: Val, pub kind: Kind }
const HOLD: [&str; 9] = ["hold", "take", "carry", "cover", "seat", "fit", "have", "contain", "use"];
const NEED: [&str; 5] = ["need", "buy", "order", "take", "get"];
/// A told amount of something, of which no more is said
fn told(n: &Np) -> bool {
    matches!(n.amt, Amt::Num(_) | Amt::Unit(..)) && n.more == 0 && n.per == Per::No && !n.other && !n.another && n.nth.is_none() && n.and.is_empty() && n.rel.is_empty() && n.size.is_none() && n.ratio.is_empty() && n.pron.is_empty() && n.own.is_none() && n.of.as_ref().is_none_or(|o| o.amt == Amt::No && o.pron.is_empty() && o.of.is_none())
}
impl Reader<'_> {
    /// How much, and of what; of a measure the thing can stand in "of paint"
    fn amount_of(&mut self, n: &Np, of: Option<&Np>) -> R<Q0> {
        let q = self.qty(&Np { post: vec![], of: n.of.clone().or(of.map(|x| Box::new(x.clone()))), ..n.clone() })?;
        if q.v.dims == crate::words::dim("money") || q.v.dims == crate::words::dim("time") { return no("what fits was not understood") }
        // In a measure told without a thing the kind may come from the talk before: it says nothing
        let bare = matches!(n.amt, Amt::Unit(..)) && n.of.is_none() && of.is_none();
        Ok(Q0 { v: q.v, kind: if bare { Kind::default() } else { q.kind } })
    }
    /// "each car", "a tin of paint", "every room"
    fn holder(&mut self, n: &Np) -> R<Option<Kind>> {
        if n.many || n.noun.is_empty() || !(["a", "each", "every"].contains(&n.det.as_str()) && n.amt == Amt::No || matches!(&n.amt, Amt::Num(x) if *x == int(1))) || n.other || n.nth.is_some() || n.own.is_some() || !n.and.is_empty() || !n.rel.is_empty() || self.b.person(&n.noun) || n.of.as_ref().is_some_and(|o| number_in(o)) { return Ok(None) }
        Ok(Some(self.kind(&Np { det: String::new(), amt: Amt::No, post: vec![], ..n.clone() })?))
    }
    pub fn fits(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let going = self.w.fits.is_some();
        if !going && (c.wh != Wh::No || !self.w.lines.is_empty() || !self.w.flows.is_empty() || !self.w.rates.is_empty()) { return Ok(false) }
        let bad = || if going { no("what this says beside how much fits was not understood") } else { Ok(false) };
        if c.not || !t.plain() || t.left || t.first || c.adj.is_some() { return bad() }
        let mut f = self.w.fits.clone().unwrap_or_default();
        if c.wh != Wh::No { return self.fits_asked(f, pps, t) }
        let of = pps.iter().position(|p| p.prep == "of" && unnamed(&p.np)).map(|i| pps[i].np.clone());
        let nums: Vec<&Np> = c.objs.iter().chain(&c.subj).filter(|n| number_in(n)).collect();
        let to = c.to.as_deref();
        // "Each car takes 4 children"
        let hold = HOLD.contains(&c.verb.as_str()) && matches!(c.modal.as_str(), "" | "can") && !c.passive && to.is_none();
        if let (true, Some(s), Some(n), None) = (hold, &c.subj, c.objs.iter().find(|n| told(n)), &f.each) {
            if c.objs.iter().filter(|x| !std::ptr::eq(*x, n)).count() == 0 && n.post.is_empty() && !(c.verb == "have" && matches!(n.amt, Amt::Unit(..))) && pps.iter().all(|p| p.prep == "of" && of.is_some()) {
                if let Some(k) = self.holder(s)? {
                    if !going && self.pick(2) == 0 { return Ok(false) }
                    let q = self.amount_of(n, of.as_ref())?;
                    if matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() || q.kind == k { return no("what fits was not understood") }
                    let v = self.told_var(&format!("what one {} holds", show(&k, false)), &q.v)?;
                    self.w.note(format!("one {}: {}", show(&k, false), self.much(&q.v, &q.kind)));
                    self.w.kind = Some(q.kind.clone());
                    f.each = Some((k, Q0 { v, ..q }));
                    self.w.fits = Some(f);
                    return Ok(true);
                }
            }
        }
        // "..., 4 at each table", "8 to a bag"
        if let (true, Some(all), None, [n]) = (going && c.short, &f.all, &f.each, nums.as_slice()) {
            let _ = all;
            if let ([p], true) = (pps.as_slice(), told(n) || matches!(n.amt, Amt::Num(_)) && n.noun.is_empty()) { if ["at", "in", "on", "to"].contains(&p.prep.as_str()) { if let Some(k) = self.holder(&p.np)? {
                let Amt::Num(x) = &n.amt else { return bad() };
                let kind = f.all.as_ref().unwrap().kind.clone();
                if !n.noun.is_empty() && self.kind(&Np { amt: Amt::No, ..(*n).clone() })? != kind { return bad() }
                self.w.heard.push(x.clone());
                self.w.note(format!("one {}: {x}", show(&k, false)));
                let v = self.told_var(&format!("what one {} holds", show(&k, false)), &Val::num(x.clone()))?;
                pps.clear();
                f.each = Some((k, Q0 { v, kind }));
                self.w.fits = Some(f);
                return Ok(true);
            } } }
            return bad();
        }
        // "Seventy cookies are packed 8 to a bag"
        if let (false, "pack", true, Some(s), [o], [p]) = (going, c.verb.as_str(), c.passive, &c.subj, c.objs.as_slice(), pps.as_slice()) {
            if let (true, true, Amt::Num(x), true, Amt::Num(y)) = (told(s) && s.post.is_empty() && !s.noun.is_empty(), told(o) && o.post.is_empty() && o.noun.is_empty(), &o.amt, ["to", "in"].contains(&p.prep.as_str()), &s.amt) { if let Some(k) = self.holder(&p.np)? {
                if self.pick(2) == 0 { return Ok(false) }
                let (x, y) = (x.clone(), y.clone());
                let kind = self.kind(&Np { amt: Amt::No, ..s.clone() })?;
                self.w.heard.extend([x.clone(), y.clone()]);
                pps.clear();
                self.w.note(format!("{y} {} in all, {x} in one {}", show(&kind, true), show(&k, false)));
                let (all, one) = (self.told_var(&show(&kind, true), &Val::num(y))?, self.told_var(&format!("what one {} holds", show(&k, false)), &Val::num(x))?);
                self.w.kind = Some(kind.clone());
                self.w.fits = Some(Fits { each: Some((k, Q0 { v: one, kind: kind.clone() })), all: Some(Q0 { v: all, kind }) });
                return Ok(true);
            } }
        }
        // "There are 1300 kg of sand to move", "25 children want to ride", "I need to paint 65 square metres"
        let want = ["be", "want", "need", "have", "ride", "go", "travel", "sit", "come"].contains(&c.verb.as_str()) || c.modal == "must" || c.modal == "want";
        let inner: Vec<&Np> = to.iter().flat_map(|x| x.objs.iter()).filter(|n| number_in(n)).collect();
        if to.is_some_and(|x| x.not || x.pps.iter().any(|p| number_in(&p.np)) || x.to.is_some() || x.subj.is_some()) || c.passive || !matches!(c.modal.as_str(), "" | "must" | "want") { return bad() }
        let one: Vec<&Np> = nums.iter().chain(&inner).copied().collect();
        let (true, None, [n]) = (want, &f.all, one.as_slice()) else { return bad() };
        if !told(n) || !n.post.is_empty() || matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() || pps.iter().any(|p| number_in(&p.np) || !["of", "in", "to", "at", "for", "on"].contains(&p.prep.as_str())) { return bad() }
        // Who has them, or that there are some, says nothing about their number
        if c.verb == "be" && c.subj.as_ref().is_none_or(|s| s.pron != "there") { return bad() }
        // "A wall has 90 square metres": what is done with it was not said
        if c.verb == "have" && matches!(n.amt, Amt::Unit(..)) && !c.subj.as_ref().is_some_and(|s| !s.pron.is_empty() && !["it", "that", "this"].contains(&s.pron.as_str()) || !s.name.is_empty() || self.b.person(&s.noun)) { return bad() }
        if !going && self.pick(2) == 0 { return Ok(false) }
        let q = self.amount_of(n, of.as_ref())?;
        if of.is_some() { pps.retain(|p| p.prep != "of") }
        self.silent(pps, t)?;
        let v = self.told_var(&if q.kind.noun.is_empty() { "all of it".into() } else { show(&q.kind, true) }, &q.v)?;
        self.w.note(format!("{} in all", self.much(&q.v, &q.kind)));
        self.w.kind = Some(q.kind.clone());
        f.all = Some(Q0 { v, ..q });
        self.w.fits = Some(f);
        Ok(true)
    }
    fn fits_asked(&mut self, mut f: Fits, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let bad = || no("what is asked about how much fits was not understood");
        let Some((k, one)) = f.each.clone() else { return bad() };
        // "How many rooms do they need", "how many baskets does he fill"
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        let Some(o) = all.iter().find(|n| asks(n)).copied() else { return bad() };
        if c.wh != Wh::Amount || o.amt != Amt::Ask || o.more != 0 || o.per != Per::No || o.noun.is_empty() || o.of.is_some() || !o.post.is_empty() { return bad() }
        let full = o.marks.iter().any(|m| ["full", "whole", "complete"].contains(&m.as_str()));
        let k2 = self.kind(&Np { marks: o.marks.iter().filter(|m| !["full", "whole", "complete"].contains(&m.as_str())).cloned().collect(), amt: Amt::No, ..o.clone() })?;
        if !self.covers(&k2, &k) { return bad() }
        let to = c.to.as_deref();
        let need = NEED.contains(&c.verb.as_str()) && (c.modal == "must" || c.verb == "be" || ["need", "have"].contains(&c.verb.as_str()) || c.passive) || c.verb == "have" && to.is_some_and(|x| NEED.contains(&x.verb.as_str()));
        let fill = ["fill", "make", "pour", "pack", "load"].contains(&c.verb.as_str());
        if !need && !fill || c.modal == "can" && need { return bad() }
        // "to take 50 children to the zoo", "from 2 kg of wax", "for 65 square metres"
        let mut told_here: Vec<(Np, Option<Np>)> = vec![];
        let of = pps.iter().position(|p| p.prep == "of" && unnamed(&p.np)).map(|i| pps.remove(i).np);
        for n in all.iter().copied().chain(to.iter().flat_map(|x| x.objs.iter())).filter(|n| !asks(n)) { if number_in(n) { told_here.push((n.clone(), None)) } }
        let mut keep = vec![];
        for p in std::mem::take(pps) { if number_in(&p.np) { if !["for", "from", "with", "out of"].contains(&p.prep.as_str()) { return bad() } told_here.push((p.np.clone(), of.clone())) } else { keep.push(p) } }
        if to.is_some_and(|x| x.not || x.pps.iter().any(|p| number_in(&p.np)) || x.to.is_some()) { return bad() }
        *pps = keep;
        if let [(n, of)] = told_here.as_slice() {
            if f.all.is_some() || !told(n) || !n.post.is_empty() || matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() { return bad() }
            let q = self.amount_of(n, of.as_ref())?;
            let v = self.told_var(&if q.kind.noun.is_empty() { "all of it".into() } else { show(&q.kind, true) }, &q.v)?;
            f.all = Some(Q0 { v, ..q });
        } else if !told_here.is_empty() { return bad() }
        let Some(a) = f.all else { return no("how much there is in all was not said") };
        let same = a.v.dims == one.v.dims && if a.v.dims.is_empty() { a.kind == one.kind || a.kind.marks.is_empty() && self.covers(&a.kind, &one.kind) } else { a.kind == one.kind || a.kind.noun.is_empty() || one.kind.noun.is_empty() };
        if !same { return no("whether this fits in there was not said") }
        self.silent(pps, t)?;
        let n = self.whole(&show(&k, true));
        if need || full || fill && c.modal == "can" {
            self.w.wholes.push(Whole { q: n.p.vars()[0], a: a.v.p, b: one.v.p, up: need && !full });
            self.w.note(format!("the question: how many {}, {}", show(&k, true), if need && !full { "so that everything has its place" } else { "and only full ones" }));
        } else {
            self.equal(&n.mul(&one.v), &a.v)?;
            self.w.note(format!("the question: how many {}", show(&k, true)));
        }
        self.ask(n, None, Form::Number, &k.noun);
        Ok(true)
    }
}
/// "of paint": only a thing
fn unnamed(n: &Np) -> bool {
    !number_in(n) && !n.noun.is_empty() && n.det.is_empty() && n.of.is_none() && n.own.is_none()
}
