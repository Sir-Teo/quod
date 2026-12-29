//! The verb and what stands behind it.
use super::parts::*;
use super::words::*;
use crate::words::Form;

impl<'a> Grammar<'a> {
    fn past(&self, i: usize) -> usize {
        // "has already sold": words between the parts of a verb
        let mut j = i;
        while self.adv(j).first().is_some_and(|a| a.1 == j + 1 && (a.0 == "together" || self.b.sense(&a.0, "adv").is_some_and(|s| s.has("mid")))) { j += 1 }
        j
    }
    /// The verb itself in one of these forms
    pub(super) fn main(&self, i: usize, forms: &[Form], c: &Clause) -> Ways<Clause> {
        let i2 = self.past(i);
        let mut c = c.clone();
        c.advs.extend(self.t[i..i2].iter().map(|t| t.w.clone()));
        let i = i2;
        let mut by: Vec<(String, Vec<usize>, Form, usize)> = vec![];
        for n in [3, 2, 1] {
            if i + n > self.t.len() || self.t[i..i + n].iter().any(|t| t.mark()) { continue }
            let s = self.t[i..i + n].iter().map(|t| t.w.as_str()).collect::<Vec<_>>().join(" ");
            for (k, f) in self.b.verb(&s) {
                if !forms.contains(f) { continue }
                let w = &self.b.senses[*k].word;
                match by.iter_mut().find(|b| b.0 == *w && b.2 == *f) { Some(b) => if !b.1.contains(k) { b.1.push(*k) }, None => by.push((w.clone(), vec![*k], *f, i + n)) }
            }
        }
        by.into_iter().map(|(verb, senses, f, e)| {
            let mut c = Clause { verb, senses, ..c.clone() };
            if f == Form::Past { c.tense = Tense::Past }
            (c, e)
        }).collect()
    }
    /// What follows a helping verb
    pub(super) fn rest(&self, aux: &str, i: usize, c: &Clause) -> Ways<Clause> {
        let mut c = c.clone();
        let mut r = vec![];
        let mut i = i;
        if self.w(i) == "not" { c.not = true; i += 1 }
        let plain = |c: &Clause, i: usize| -> Ways<Clause> {
            let mut r = self.main(i, &[Form::Base], c);
            let j = self.past(i);
            let mut c = c.clone();
            c.advs.extend(self.t[i..j].iter().map(|t| t.w.clone()));
            let i = j;
            if self.w(i) == "be" { r.extend(self.rest("is", i + 1, &Clause { tense: c.tense, ..c.clone() })) }
            if self.w(i) == "have" { r.extend(self.rest("have", i + 1, &Clause { ..c.clone() })) }
            r
        };
        match aux {
            "do" | "does" | "did" => { if aux == "did" { c.tense = Tense::Past } r = plain(&c, i) }
            "is" | "are" | "was" | "were" | "am" | "been" => {
                if aux.starts_with('w') { c.tense = Tense::Past }
                r.extend(self.main(i, &[Form::Ing], &c));
                if self.w(i) == "being" { r.extend(self.main(i + 1, &[Form::Done], &Clause { passive: true, ..c.clone() })) }
                r.extend(self.main(i, &[Form::Done], &Clause { passive: true, ..c.clone() }));
                if self.w(i) == "going" && self.w(i + 1) == "to" { r.extend(plain(&Clause { tense: Tense::Will, ..c.clone() }, i + 2)) }
                r.push((Clause { verb: "be".into(), ..c }, i));
            }
            "has" | "have" | "had" => {
                if aux == "had" { c.tense = Tense::Past }
                let p = Clause { perfect: true, ..c.clone() };
                for (x, e) in self.main(i, &[Form::Done], &p) { if x.verb == "get" { r.push((Clause { verb: "have".into(), senses: vec![], perfect: false, ..x.clone() }, e)) } r.push((x, e)) }
                if self.w(i) == "been" { r.extend(self.rest("been", i + 1, &p)) }
                if self.w(i) == "to" { r.extend(plain(&Clause { modal: "must".into(), ..c.clone() }, i + 1)) }
                r.push((Clause { verb: "have".into(), ..c }, i));
            }
            _ => {
                if has("will would shall", aux) { c.tense = Tense::Will }
                c.modal = aux.into();
                if aux == "would" && self.w(i) == "like" && self.w(i + 1) == "to" { c.modal = "want".into(); return plain(&c, i + 2) }
                r = plain(&c, i)
            }
        }
        r
    }
    pub(super) fn aux(&self, i: usize) -> bool {
        self.is(i, "do does did is are was were am has have had") || self.is(i, MODALS)
    }
    /// The verb with its helpers
    fn verb(&self, i: usize, c: Clause) -> Ways<Clause> {
        let mut c = c;
        let j = self.past(i);
        c.advs.extend(self.t[i..j].iter().map(|t| t.w.clone()));
        let i = j;
        let mut r = vec![];
        if self.aux(i) { r.extend(self.rest(self.w(i), i + 1, &c)) }
        if self.w(i) == "used" && self.w(i + 1) == "to" {
            let c = Clause { tense: Tense::Past, modal: "used".into(), ..c.clone() };
            r.extend(self.main(i + 2, &[Form::Base], &c));
            if self.w(i + 2) == "be" { r.push((Clause { verb: "be".into(), ..c.clone() }, i + 3)) }
            if self.w(i + 2) == "have" { r.push((Clause { verb: "have".into(), ..c.clone() }, i + 3)) }
        }
        if !self.is(i, "do does did is are was were am has have had") {
            r.extend(self.main(i, &[Form::Base, Form::Third, Form::Past], &c));
        } else if self.is(i, "do does did") { r.extend(self.main(i, &[Form::Base, Form::Third, Form::Past], &c)) }
        // wants to buy, needs to pay
        for (x, e) in r.clone() {
            if !["want", "need", "plan", "try", "hope", "decide"].contains(&x.verb.as_str()) || self.w(e) != "to" { continue }
            let m = Clause { modal: if x.verb == "need" { "must".into() } else { "want".into() }, verb: String::new(), senses: vec![], ..x };
            r.extend(self.main(e + 1, &[Form::Base], &m));
            if self.w(e + 1) == "have" { r.push((Clause { verb: "have".into(), ..m }, e + 2)) }
        }
        r
    }
    pub(super) fn vp(&self, i: usize, c: Clause) -> Ways<Clause> {
        self.verb(i, c).into_iter().flat_map(|(c, j)| self.args(c, j, 0)).collect()
    }
    /// Objects, places, times and words of manner after the verb
    pub(super) fn args(&self, c: Clause, i: usize, n: usize) -> Ways<Clause> {
        let mut c = c;
        c.at.1 = i;
        let mut r = vec![(c.clone(), i)];
        if n > 6 || self.end(i) || !self.spend(i) { return r }
        let mut i = i;
        if self.w(i) == "," {
            // Only something small can follow a comma and still belong to this clause
            if self.adv(i + 1).is_empty() && self.pp(i + 1).is_empty() && self.adj(i + 1).is_empty() { return r }
            i += 1;
        }
        let comma = i > c.at.1;
        for (a, e) in self.adv(i) { let mut d = c.clone(); d.advs.push(a); r.extend(self.args(d, e, n + 1)) }
        for (p, e) in self.pp(i) { let mut d = c.clone(); d.pps.push(p); r.extend(self.args(d, e, n + 1)) }
        // "cuts a piece off"
        if !c.objs.is_empty() && !self.is(i, "for of") {
            let long = format!("{} {}", c.verb, self.w(i));
            let s: Vec<usize> = self.b.senses.iter().enumerate().filter(|(_, s)| s.class == "verb" && s.word == long).map(|x| x.0).collect();
            if !s.is_empty() && !c.verb.contains(' ') { r.extend(self.args(Clause { verb: long, senses: s, ..c.clone() }, i + 1, n + 1)) }
        }
        if c.adj.is_none() && !c.passive {
            // "got 18 words right"
            if let (false, true, Some(o)) = (comma, ["get", "have", "find", "leave", "answer", "spell"].contains(&c.verb.as_str()) && self.b.sense(self.w(i), "adj").is_some_and(|s| s.has("state")), c.objs.last()) {
                if !unnumbered(o) || asks_np(o) { let mut d = c.clone(); let k = d.objs.len() - 1; d.objs[k].state = self.w(i).into(); r.extend(self.args(d, i + 1, n + 1)) }
            }
            for (a, e) in self.adj(i) {
                if comma && a.than.is_none() { continue }
                let state = a.deg == Deg::Plain && a.by == Amt::No;
                if state && !["be", "become", "get", "come out", "stay", "turn", "go", "look", "stand"].contains(&c.verb.as_str()) { continue }
                r.extend(self.args(Clause { adj: Some(a), ..c.clone() }, e, n + 1))
            }
        }
        if comma { return r }
        if c.objs.len() < 2 && c.to.is_none() && (!c.pps.iter().any(|p| p.np.at.1 == i) || !c.objs.is_empty()) || c.objs.is_empty() && c.pps.len() == 1 && !self.is(i, "a") {
            for (o, e) in self.np(i) {
                if o.pron == "i" || o.pron == "he" || o.pron == "there" { continue }
                // "2 books" is one phrase
                if self.num(i.wrapping_sub(1)).is_some() && c.objs.last().is_some_and(|x| matches!(x.amt, Amt::Num(_)) && x.at.1 == i) && o.det.is_empty() && o.amt == Amt::No && o.pron.is_empty() && o.name.is_empty() && o.own.is_none() { continue }
                let mut d = c.clone();
                d.objs.push(o);
                r.extend(self.args(d, e, n + 1));
            }
            if c.objs.is_empty() && c.verb == "be" { for (o, e) in self.many(i) {
                // "are 135 cm and 145 cm tall"
                if let Some(q) = self.b.sense(self.w(e), "adj").and_then(|s| s.get("of")).filter(|_| c.verb == "be") { let mut d = c.clone(); d.objs.push(Np { noun: q.into(), ..o.clone() }); r.extend(self.args(d, e + 1, n + 1)) }
                 let mut d = c.clone(); d.objs.push(o); r.extend(self.args(d, e, n + 1)) } }
            else if c.objs.is_empty() { for (o, e) in self.many(i) { if o.and.iter().all(|x| !unnumbered(x) || x.det == "a" || x.ratio.len() == 1) || self.is(e, "in at to with together") { let mut d = c.clone(); d.objs.push(o); r.extend(self.args(d, e, n + 1)) } } }
        }
        if self.w(i) == "to" && c.to.is_none() {
            let v = Clause { at: (i, i), ..Clause::default() };
            let mut ways = self.main(i + 1, &[Form::Base], &v);
            if self.w(i + 1) == "be" { ways.push((Clause { verb: "be".into(), ..v.clone() }, i + 2)) }
            if self.w(i + 1) == "have" { ways.push((Clause { verb: "have".into(), ..v }, i + 2)) }
            for (v, j) in ways { for (v, e) in self.args(v, j, n + 1) {
                // "buys flour to bake bread": what for, and no number in it
                if !c.objs.is_empty() && !has(AIMS, &c.verb) && !crate::clause::numbered(&v) && v.to.is_none() { let mut d = c.clone(); d.advs.push("to do something".into()); r.push((d, e)) }
                r.push((Clause { to: Some(Box::new(v)), ..c.clone() }, e)) } }
        }
        r
    }
}
