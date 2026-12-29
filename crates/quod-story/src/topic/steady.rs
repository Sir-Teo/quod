//! So much of one thing goes with so much of another: 3 eggs make 12 pancakes, 7 litres for 100 km. For another amount of one of
//! them the other is asked. Only what grows in step is read here: time never is, because three shirts dry as fast as one.
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::world::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Steady {
    /// Who or what this is told of, with its owner: the car and not the truck
    pub user: Vec<String>,
    pub a: (Val, Kind),
    pub b: (Val, Kind),
    /// Another amount of one of the two, told before the question
    pub now: Option<(Val, Kind)>,
}
const USE: [&str; 6] = ["use", "need", "take", "burn", "require", "consume"];
const MAKE: [&str; 3] = ["make", "give", "yield"];
/// "Tom", "Tom's car", "the car": nothing for "I" and "you"
fn by(n: &Np) -> Vec<String> {
    let mut v = vec![];
    if number_in(&Np { own: None, post: vec![], ..n.clone() }) { return v }
    v.extend(n.own.iter().filter(|o| o.pron.is_empty()).map(|o| if o.name.is_empty() { o.noun.clone() } else { o.name.clone() }));
    v.push(if n.name.is_empty() { n.noun.clone() } else { n.name.clone() });
    v.extend(n.marks.iter().cloned());
    v.retain(|x| !x.is_empty());
    v
}
impl Reader<'_> {
    /// A told amount: a measure, "of" something or not, or so many things
    fn share_of(&mut self, n: &Np, of: Option<&Np>) -> R<Option<(Val, Kind)>> {
        // "a trip of 340 km", "a 300 km trip"
        let journey = |r: &Self, n: &Np| r.b.flag(&n.noun, "journey") || ["trip", "journey", "tour", "drive"].contains(&n.noun.as_str());
        if journey(self, n) && n.amt == Amt::No {
            if let (Some((x, u)), None) = (&n.size, &n.of) { self.w.heard.push(x.clone()); return Ok(Some((Val::of(x * &u.size, u.dims.clone()), Kind::default()))) }
            if let (None, Some(o)) = (&n.size, n.of.as_deref().or(of)) { if o.noun.is_empty() { return self.share_of(o, None) } }
            return Ok(None);
        }
        let plain = n.more == 0 && !n.other && !n.another && n.nth.is_none() && n.and.is_empty() && n.rel.is_empty() && n.size.is_none() && n.pron.is_empty() && n.own.is_none() && n.post.is_empty() && matches!(n.per, Per::No) && n.name.is_empty();
        if !plain || !matches!(n.amt, Amt::Num(_) | Amt::Unit(..)) || matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() { return Ok(None) }
        let of = n.of.as_deref().or(of);
        if of.is_some_and(|o| number_in(o) || !o.pron.is_empty() || o.noun.is_empty() || o.of.is_some()) { return Ok(None) }
        let (v, x) = match &n.amt { Amt::Num(x) => (Val::num(x.clone()), x.clone()), Amt::Unit(x, u) => (Val::of(x * &u.size, u.dims.clone()), x.clone()), _ => return Ok(None) };
        if v.dims == crate::words::dim("time") || v.dims == crate::words::dim("year") || v.dims == crate::words::dim("money") || x.is_zero() { return Ok(None) }
        let k = if matches!(n.amt, Amt::Num(_)) { self.kind(&Np { amt: Amt::No, det: String::new(), of: of.map(|o| Box::new(o.clone())), marks: n.marks.iter().filter(|m| !["identical", "same", "equal"].contains(&m.as_str())).cloned().collect(), ..n.clone() })? } else if let Some(o) = of { self.kind(&Np { det: String::new(), ..o.clone() })? } else { Kind::default() };
        self.w.heard.push(x);
        Ok(Some((v, k)))
    }
    fn like(a: &(Val, Kind), b: &(Val, Kind)) -> bool {
        a.0.dims == b.0.dims && if a.0.dims.is_empty() { a.1 == b.1 } else { a.1 == b.1 || a.1.noun.is_empty() || b.1.noun.is_empty() }
    }
    pub fn steady(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let going = self.w.steady.is_some();
        let bad = || if going { no("what this says beside the two amounts was not understood") } else { Ok(false) };
        if !going && (c.wh != Wh::No || !self.w.lines.is_empty() || !self.w.flows.is_empty()) { return Ok(false) }
        if c.not || !t.plain() || t.left || t.first || t.each || t.joint || c.to.is_some() && c.wh == Wh::No { return bad() }
        if c.wh != Wh::No { return self.steady_asked(pps, t) }
        if !matches!(c.modal.as_str(), "" | "can") || c.passive { return bad() }
        let of = pps.iter().position(|p| p.prep == "of" && !number_in(&p.np) && !p.np.noun.is_empty()).map(|i| pps[i].np.clone());
        if let Some(mut s) = self.w.steady.clone() {
            // "I am cooking 6 cups of rice", "I am cooking for 10 people", "I have 9 eggs"
            let all: Vec<&Np> = c.objs.iter().chain(pps.iter().filter(|p| ["for", "with"].contains(&p.prep.as_str())).map(|p| &p.np)).filter(|n| number_in(n)).collect();
            if s.now.is_some() || all.len() != 1 || !["be", "have", "cook", "bake", "want"].contains(&c.verb.as_str()) || c.adj.is_some() || !c.subj.as_ref().is_some_and(|s| ["i", "we"].contains(&s.pron.as_str()) || !s.name.is_empty() || ["he", "she"].contains(&s.pron.as_str())) { return bad() }
            if c.objs.iter().any(|o| !number_in(o) && !["cooking", "baking", "making"].contains(&o.noun.as_str())) || c.verb == "be" && c.objs.iter().all(number_in) { return bad() }
            let Some(q) = self.share_of(all[0], of.as_ref())? else { return bad() };
            pps.retain(|p| !(number_in(&p.np) || p.prep == "of"));
            self.silent(pps, t)?;
            if !Self::like(&q, &s.a) && !Self::like(&q, &s.b) { return bad() }
            let v = self.told_var("the amount there is now", &q.0)?;
            self.w.note(format!("now it is {}", self.much(&q.0, &q.1)));
            s.now = Some((v, q.1));
            self.w.steady = Some(s);
            return Ok(true);
        }
        let Some(subj) = &c.subj else { return Ok(false) };
        if c.adj.is_some() { return Ok(false) }
        let [o] = c.objs.as_slice() else { return Ok(false) };
        // "3 eggs make 12 pancakes", "6 identical books weigh 4.2 kg"
        let (a, b, pack) = if matches!(subj.amt, Amt::Num(_)) && !self.b.person(&subj.noun) && (MAKE.contains(&c.verb.as_str()) || c.verb == "weigh" && subj.marks.iter().any(|m| m == "identical" || m == "same" || m == "equal")) {
            (subj.clone(), o.clone(), None)
        } else if USE.contains(&c.verb.as_str()) && !number_in(subj) && !matches!(subj.pron.as_str(), "they") {
            // "for 100 km", "for every 2 cups", "per 100 km"
            if let Per::Of(p) = &o.per { (Np { per: Per::No, ..o.clone() }, Np { det: String::new(), ..(**p).clone() }, None) }
            else {
                let Some(i) = pps.iter().position(|p| ["for", "per"].contains(&p.prep.as_str()) && number_in(&p.np)) else { return Ok(false) };
                (o.clone(), Np { det: String::new(), ..pps[i].np.clone() }, Some(i))
            }
        } else { return Ok(false) };
        // One of something is a rate, and that is read elsewhere
        if matches!(&b.amt, Amt::Num(x) | Amt::Unit(x, _) if x.is_one()) && !matches!(b.amt, Amt::Unit(..)) { return Ok(false) }
        if self.pick(2) == 0 { return Ok(false) }
        let of_b = pack.is_some() && a.of.is_some();
        let (Some(a), Some(b)) = (self.share_of(&a, if of_b { None } else { of.as_ref() })?, self.share_of(&b, if of_b { of.as_ref() } else { None })?) else { return no("what goes with what was not understood") };
        if let Some(i) = pack { pps.remove(i); }
        pps.retain(|p| p.prep != "of");
        if Self::like(&a, &b) { return no("what goes with what was not understood") }
        self.silent(pps, t)?;
        self.w.note(format!("{} go with {}", self.much(&a.0, &a.1), self.much(&b.0, &b.1)));
        let name = |r: &Self, q: &(Val, Kind)| if q.1.noun.is_empty() { format!("the {} that are told", r.number(&q.0)) } else { format!("the {} that are told", show(&q.1, true)) };
        let (na, nb) = (name(self, &a), name(self, &b));
        let (x, y) = (self.told_var(&na, &a.0)?, self.told_var(&nb, &b.0)?);
        self.w.steady = Some(Steady { user: by(subj), a: (x, a.1), b: (y, b.1), now: None });
        Ok(true)
    }
    fn steady_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let Some(s) = self.w.steady.clone() else { return Ok(false) };
        let bad = || no("what is asked about the two amounts was not understood");
        if c.wh != Wh::Amount || c.adj.is_some() && !c.adj.as_ref().is_some_and(|a| a.word == "far" && a.by == Amt::Ask) || c.to.is_some() { return bad() }
        if !(USE.contains(&c.verb.as_str()) || MAKE.contains(&c.verb.as_str()) || ["be", "get", "weigh", "go", "drive", "cook", "bake", "have"].contains(&c.verb.as_str())) { return bad() }
        let of = pps.iter().position(|p| p.prep == "of" && !p.np.noun.is_empty() && !number_in(&p.np)).map(|i| pps.remove(i).np);
        let of_n = pps.iter().position(|p| p.prep == "of" && number_in(&p.np)).map(|i| pps.remove(i).np);
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        // Another amount in the question
        let mut told: Vec<Np> = all.iter().filter(|n| !asks(n) && number_in(n)).map(|n| (**n).clone()).collect();
        let mut keep = vec![];
        for p in std::mem::take(pps) { let trip = ["trip", "journey", "tour", "drive"].contains(&p.np.noun.as_str()); if number_in(&p.np) || trip && of_n.is_some() { if !["for", "with", "on", "from", "over"].contains(&p.prep.as_str()) { return bad() } told.push(p.np) } else { keep.push(p) } }
        *pps = keep;
        let mut s = s;
        if let [n] = told.as_slice() {
            if s.now.is_some() { return bad() }
            // "10 of these books"
            let n = if let (Amt::Num(_), true, Some(o)) = (&n.amt, n.noun.is_empty(), n.of.as_deref().filter(|o| ["these", "those"].contains(&o.det.as_str()) && !number_in(o))) { Np { of: None, noun: o.noun.clone(), marks: o.marks.clone(), ..n.clone() } } else { n.clone() };
            let Some(q) = self.share_of(&n, of_n.as_ref())? else { return bad() };
            let v = self.told_var("the other amount", &q.0)?;
            s.now = Some((v, q.1));
        } else if !told.is_empty() { return bad() }
        // "How many litres does a truck need", when a car was told of
        if let Some(n) = c.subj.as_ref().filter(|n| !asks(n)) { let u = by(n); if !u.is_empty() && !s.user.is_empty() && u != s.user && u != s.user[..1] { return no("whether this holds for another one too was not said") } }
        let Some(now) = s.now.clone() else { return no("for how much this is asked was not said") };
        let (this, other) = if Self::like(&now, &s.a) { (s.a.clone(), s.b.clone()) } else if Self::like(&now, &s.b) { (s.b.clone(), s.a.clone()) } else { return bad() };
        // The asked amount has to be of the other thing
        let unit = self.asked_unit();
        let far = c.adj.is_some();
        let o = all.iter().find(|n| asks(n)).copied();
        if far == o.is_some() { return bad() }
        if far { if other.0.dims != crate::words::dim("len") { return bad() } } else if let Some(o) = o {
            if o.more != 0 || o.per != Per::No || o.of.as_ref().is_some_and(|x| number_in(x)) || !o.post.is_empty() { return bad() }
            let bare = o.noun.is_empty() && o.of.is_none() && of.is_none();
            if let Some(u) = &unit { if u.dims != other.0.dims { return bad() } }
            if bare { if unit.is_none() && c.verb != "weigh" { return bad() } }
            else {
                let k = if o.noun.is_empty() || !o.many && o.of.is_some() { self.kind(o.of.as_deref().or(of.as_ref()).unwrap_or(o))? } else { self.kind(&Np { amt: Amt::No, of: o.of.clone().or(of.clone().map(Box::new)), ..o.clone() })? };
                if k != other.1 { return bad() }
            }
        }
        self.silent(pps, t)?;
        let v = self.unknown("what is asked for", &other.0.dims);
        self.w.note(format!("the question: in the same proportion, {}", if other.1.noun.is_empty() { "how much that is".into() } else { format!("how {} {}", if other.0.dims.is_empty() { "many" } else { "much" }, show(&other.1, other.0.dims.is_empty())) }));
        self.assume(&v.mul(&this.0), &other.0.mul(&now.0), "Both amounts grow in step.")?;
        self.ask(v, unit, Form::Number, &other.1.noun.clone());
        Ok(true)
    }
}
