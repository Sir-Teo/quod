//! Two kinds of which only the number in all and the number of their legs, wheels or coins' worth is told.
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::world::*;
use quod_num::Rat;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Heads {
    /// Each kind with how many of it there are
    pub kinds: Vec<(Kind, Val)>,
    pub counted: bool,
    pub limbs: bool,
    /// Whose they are, if it was said
    pub owner: String,
}
/// The words that count them all
const ALL: [&str; 4] = ["head", "animal", "vehicle", "creature"];
impl Reader<'_> {
    /// How many legs or wheels one of these has, by nature
    fn limbs(&self, noun: &str, limb: &str) -> Option<Rat> {
        self.b.fact(noun, &format!("{limb}s")).and_then(|x| Rat::parse(&x))
    }
    pub fn heads(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not || !t.plain() || !c.modal.is_empty() || c.adj.is_some() || t.each || t.left { return Ok(false) }
        if c.wh != Wh::No {
            let Some(h) = self.w.herd.clone() else { return Ok(false) };
            if h.kinds.len() != 2 { return no("which two kinds these are was not understood") }
            if c.subj.as_ref().is_some_and(|s| !s.name.is_empty() && !h.owner.is_empty() && s.name != h.owner) { return no("whose animals these are was not understood") }
            let v: Vec<&Np> = c.objs.iter().chain(&c.subj).filter(|n| asks(n)).collect();
            let [o] = v[..] else { return no("what is asked about them was not understood") };
            if c.wh != Wh::Amount || !["be", "have", "see", "count"].contains(&c.verb.as_str()) || o.more != 0 || o.per != Per::No || o.of.is_some() || o.amt != Amt::Ask { return no("what is asked about them was not understood") }
            let k = self.kind(o)?;
            let Some((_, x)) = h.kinds.iter().find(|x| x.0 == k) else { return no("what is asked about them was not understood") };
            if !h.counted || !h.limbs { return open("how many there are in all, or how many legs or wheels, was not said") }
            self.silent(pps, t)?;
            self.w.note(format!("the question: how many of them are {}", show(&k, true)));
            self.ask(x.clone(), None, Form::Number, &k.noun);
            return Ok(true);
        }
        if !["be", "have", "see", "count"].contains(&c.verb.as_str()) { return Ok(false) }
        if !self.w.lines.is_empty() || !self.w.flows.is_empty() { return Ok(false) }
        let limb = |n: &Np| ["leg", "wheel"].contains(&n.noun.as_str());
        let two = |r: &Self, v: &[Np]| -> bool { let [a, b] = v else { return false }; [a, b].iter().all(|n| n.amt == Amt::No && n.many && n.marks.is_empty() && n.of.is_none() && n.rel.is_empty() && !n.other) && a.noun != b.noun && ["leg", "wheel"].iter().any(|l| r.limbs(&a.noun, l).is_some() && r.limbs(&b.noun, l).is_some() && r.limbs(&a.noun, l) != r.limbs(&b.noun, l)) };
        let mut h = self.w.herd.clone();
        // "among his cows and ducks"
        let among = pps.iter().position(|p| ["among", "of"].contains(&p.prep.as_str()) && two(self, &p.np.and));
        let told = match (among, c.objs.as_slice()) { (Some(i), _) => Some(pps.remove(i).np.and), (None, [o]) if two(self, &o.and) => Some(o.and.clone()), _ => None };
        let only = among.is_none() && told.is_some();
        if let Some(v) = told {
            if h.is_some() { return no("which two kinds these are was not understood") }
            let mut kinds = vec![];
            for n in &v { let k = self.kind(&Np { own: None, post: vec![], ..n.clone() })?; let x = self.whole(&show(&k, true)); kinds.push((k, x)) }
            self.w.note(format!("two kinds: {} and {}", show(&kinds[0].0, true), show(&kinds[1].0, true)));
            h = Some(Heads { kinds, ..Heads::default() });
        }
        // "Uncle Joe has chickens and cows": one kind after the other
        let bare = match c.objs.as_slice() { [n] if n.amt == Amt::No && n.many && n.noun != "" && !number_in(n) && n.det.is_empty() && n.marks.is_empty() && n.pron.is_empty() && n.name.is_empty() && n.of.is_none() && n.own.is_none() && n.post.is_empty() && n.and.is_empty() => Some(n.noun.clone()), _ => None };
        let apart = |r: &Self, a: &str, b: &str| ["leg", "wheel"].iter().any(|l| r.limbs(a, l).is_some() && r.limbs(b, l).is_some() && r.limbs(a, l) != r.limbs(b, l));
        let half = match (&h, &bare) {
            (None, Some(n)) if c.verb == "have" && !c.short && ["leg", "wheel"].iter().any(|l| self.limbs(n, l).is_some()) => { if self.pick(2) == 0 { return Ok(false) } true }
            (Some(x), Some(n)) if x.kinds.len() == 1 && c.short && apart(self, &x.kinds[0].0.noun, n) => true,
            (Some(x), _) if x.kinds.len() == 1 => return no("which two kinds these are was not understood"),
            _ => false,
        };
        if half {
            let k = self.kind(&c.objs[0])?;
            let x = self.whole(&show(&k, true));
            self.w.note(show(&k, true));
            h.get_or_insert_with(Heads::default).kinds.push((k, x));
        }
        let Some(mut h) = h else { return Ok(false) };
        if !only && !half {
            // "25 heads and 70 legs", "20 vehicles with 64 wheels"
            let [o] = c.objs.as_slice() else { return no("how many of them there are was not understood") };
            let mut parts = if o.and.is_empty() { vec![o.clone()] } else { o.and.clone() };
            for p in parts.iter_mut() { if let [q] = p.post.as_slice() { if q.prep == "with" && limb(&q.np) { pps.push(q.clone()); p.post.clear() } } }
            if let Some(i) = pps.iter().position(|p| p.prep == "with" && limb(&p.np)) { parts.push(pps.remove(i).np) }
            for n in &parts {
                let Amt::Num(x) = &n.amt else { return no("how many of them there are was not understood") };
                if n.of.is_some() || n.more != 0 || n.per != Per::No || !n.marks.is_empty() || !n.post.is_empty() || !n.rel.is_empty() || n.own.is_some() { return no("how many of them there are was not understood") }
                self.w.heard.push(x.clone());
                if limb(n) {
                    let (Some(a), Some(b), false) = (self.limbs(&h.kinds[0].0.noun, &n.noun), self.limbs(&h.kinds[1].0.noun, &n.noun), h.limbs) else { return no("how many legs or wheels they have was not understood") };
                    let all = self.told_var(&format!("{}s in all", n.noun), &Val::num(x.clone()))?;
                    let s = self.plus(&h.kinds[0].1.times(&a), &h.kinds[1].1.times(&b), 1)?;
                    let of = |k: &Kind, n: &Rat, l: &str| format!("one {} has {n} {l}s", show(k, false));
                    self.w.note(format!("{x} {}s in all", n.noun));
                    self.assume(&s, &all, &format!("As usual, {} and {}.", of(&h.kinds[0].0, &a, &n.noun), of(&h.kinds[1].0, &b, &n.noun)))?;
                    h.limbs = true;
                } else if ALL.contains(&n.noun.as_str()) && !h.counted {
                    let all = self.told_var("all of them", &Val::num(x.clone()))?;
                    let s = self.plus(&h.kinds[0].1, &h.kinds[1].1, 1)?;
                    self.w.note(format!("{x} {} in all", many_of(&n.noun)));
                    self.equal(&s, &all)?;
                    h.counted = true;
                } else { return no("how many of them there are was not understood") }
            }
        }
        // "Aunt Mia has 20 animals": not those of her brother
        if let Some(n) = c.subj.as_ref().map(|s| if s.name.is_empty() { s.noun.clone() } else { s.name.clone() }).filter(|n| !n.is_empty()) {
            if !h.owner.is_empty() && h.owner != n { return no("whose animals these are was not understood") }
            h.owner = n;
        }
        if let Some(s) = &c.subj { if number_in(s) { return no("how many of them there are was not understood") } }
        self.silent(pps, t)?;
        self.w.herd = Some(h);
        Ok(true)
    }
}
