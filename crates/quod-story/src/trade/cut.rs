//! Lengths that are cut into pieces or made shorter.
use crate::clause::*;
use crate::grammar::*;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;

impl Reader<'_> {
    pub fn lengths(&self) -> Vec<usize> {
        (0..self.w.lines.len()).filter(|i| matches!(&self.w.lines[*i].key, Key::Attr { what, .. } if what == "length")).collect()
    }
    /// The length of something that is cut
    fn long(&mut self, n: Option<&Np>) -> R<Q> {
        let kind = Kind { noun: "length".into(), marks: vec![] };
        if let Some(n) = n {
            if let Some(Amt::Unit(x, u)) = n.of.as_ref().map(|o| &o.amt) { let v = self.told_var("the whole length", &Val::of(x * &u.size, u.dims.clone()))?; return Ok(Q { v, kind }) }
            if let Some((x, u)) = &n.size { let v = self.told_var("the whole length", &Val::of(x * &u.size, u.dims.clone()))?; return Ok(Q { v, kind }) }
            let e = self.thing(n)?;
            self.rels_of(n)?;
            let Some(i) = self.w.line(&Key::Attr { of: e, what: "length".into() }) else { return open("how long it is was not said") };
            return Ok(Q { v: self.level(i, false), kind });
        }
        let all = self.lengths();
        let [i] = all.as_slice() else { return open("how long it is was not said") };
        Ok(Q { v: self.level(*i, false), kind })
    }
    fn rels_of(&mut self, n: &Np) -> R<()> {
        if n.rel.is_empty() { Ok(()) } else { self.who(Some(n)).map(|_| ()) }
    }
    pub fn cut(&mut self, who: Option<Np>, what: Option<Np>, into: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.who(who.as_ref())?;
        let Some(a) = what else { return no("what is cut was not said") };
        if !t.plain() || a.per != Per::No || a.more != 0 { return no("how this is cut was not understood") }
        let size = |b: &Np| match (&b.of, &b.size) { (Some(o), _) => match &o.amt { Amt::Unit(x, u) => Some(Val::of(x * &u.size, u.dims.clone())), _ => None }, (_, Some((x, u))) => Some(Val::of(x * &u.size, u.dims.clone())), _ => None };
        let asked = asks(&a);
        let (total, b) = match into {
            // "How many pieces of 8 cm can be cut from it"
            None => { let from = Self::take(pps, "from out"); if !asked && (a.amt != Amt::No || !a.many) { return no("how this is cut was not understood") } (self.long(from.as_ref()), a.clone()) }
            Some(b) => { if asked { return no("how this is cut was not understood") } (self.long(Some(&a)), b) }
        };
        self.silent(pps, t)?;
        let kb = self.kind(&Np { of: None, size: None, ..b.clone() })?;
        if let (Amt::Num(x), None) = (&b.amt, size(&b)) {
            let n = Q { v: Val::num(x.clone()), kind: kb.clone() };
            if b.marks.iter().chain(b.of.iter().flat_map(|o| &o.marks)).any(|m| self.b.sense(m, "adj").is_some_and(|s| s.has("uneven"))) { return open("the pieces are not equally long") }
            if b.of.as_ref().is_some_and(|o| !["length", "size"].contains(&o.noun.as_str()) || o.amt != Amt::No) { return no("into what it is cut was not understood") }
            match total {
                Ok(total) => {
                    let e = self.sort(&kb);
                    let l = self.attr(e, "length")?;
                    let per = self.level(l, false);
                    // "into 6 pieces" can be long and short ones
                    let even = t.even || self.c.advs.iter().any(|a| self.says(a, "even")) || b.of.is_some() || b.marks.iter().any(|m| m.starts_with("equal") || ["same", "identical", "even"].contains(&m.as_str()));
                    self.w.note(format!("the length is cut into {x} {}{}", if even { "equal " } else { "" }, show(&kb, true)));
                    if even { self.assume(&per.times(x), &total.v, "All pieces are equally long.")? }
                    self.w.kind = Some(kb);
                    return self.there(&n);
                }
                // "cut a cake into 12 slices": the slices are there
                Err(_) => {
                    if !a.pron.is_empty() || a.amt != Amt::No || !a.rel.is_empty() || a.of.is_some() { return no("how much is cut was not said") }
                    let e = self.thing(&a)?;
                    self.w.kind = Some(kb);
                    return self.tell(&[e], n, t, false);
                }
            }
        }
        let total = total?;
        let Some(per) = size(&b) else { return open("how long the pieces are was not said") };
        if per.dims != total.v.dims { return no("the pieces measure something else") }
        let count = match &b.amt { Amt::Ask => self.qty(&Np { of: None, size: None, ..b.clone() })?.v, Amt::Num(x) => self.told_var("number of pieces", &Val::num(x.clone()))?, Amt::No if b.many => self.whole("number of pieces"), _ => return no("how many pieces was not understood") };
        self.w.note(format!("pieces of {} are cut from it", self.number(&per)));
        let per = self.told_var("length of one piece", &per)?;
        self.w.kind = Some(kb.clone());
        let i = self.pack(total, Q { v: count, kind: kb }, Some(per))?;
        self.w.packs[i].count_known = matches!(b.amt, Amt::Num(_));
        Ok(())
    }
    pub fn trim(&mut self, who: Option<Np>, amount: Option<Np>, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.who(who.as_ref())?;
        let Some(a) = amount else { return no("how much was cut off was not said") };
        let from = Self::take(pps, "from of");
        self.silent(pps, t)?;
        if self.c.wh != Wh::No || !t.plain() || t.each || a.per != Per::No || a.more != 0 { return no("what was cut off was not understood") }
        // "three pieces of 2 metres each"
        let q = match (&a.amt, &a.of) {
            (Amt::Num(n), Some(o)) if matches!(o.amt, Amt::Unit(..)) => { let q = self.qty(&Np { per: Per::No, ..(**o).clone() })?; self.w.heard.push(n.clone()); Q { v: q.v.times(n), kind: q.kind } }
            _ => self.qty(&a)?,
        };
        if q.v.dims != dim("len") { return no("how long the piece is was not said") }
        let i = match from { Some(f) => { let e = self.thing(&f)?; self.attr(e, "length")? } None => { let all = self.lengths(); let [i] = all.as_slice() else { return open("from what it is cut was not said") }; *i } };
        self.w.note(format!("{} is cut off", self.number(&q.v)));
        let v = self.told_var("what is cut off", &q.v)?;
        self.change(i, &v, false, t)
    }
}
