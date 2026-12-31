//! Flat things with four right corners, boxes and triangles: the way around, the area, what fits in, the third angle.
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, join, Dims};
use crate::world::*;

impl Reader<'_> {
    /// The area or the perimeter of something flat whose length and width were told
    pub fn rectangle(&mut self, what: &str, who: Option<usize>) -> R<Val> {
        let find = |r: &Self, w: &str| -> Vec<(usize, Val)> { r.w.lines.iter().filter(|l| l.told[0] && l.lv.len() == 1).filter_map(|l| match &l.key { Key::Attr { of, what } if what == w && who.is_none_or(|x| x == *of) => Some((*of, l.now().clone())), _ => None }).collect() };
        let (long, wide) = (find(self, "length"), find(self, "width"));
        let ([(a, x)], [(b, y)]) = (long.as_slice(), wide.as_slice()) else { return open("how long and how wide it is was not said") };
        // Only of what is flat and has four right corners this is known
        let e = &self.w.ents[*a];
        let form = e.marks.iter().any(|m| m == "rectangular") || self.b.flag(&e.noun, "flat");
        let solid = self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, what } if of == a && ["height", "depth", "thickness"].contains(&what.as_str())));
        if !form || solid || e.marks.iter().any(|m| ["triangular", "round", "circular", "oval", "curved", "irregular"].contains(&m.as_str())) { return no(format!("what form {} has was not said", self.call(*a))) }
        if a != b { return open("how long and how wide it is was not said") }
        let v = if what == "area" { x.mul(y) } else { self.plus(x, y, 1)?.times(&int(2)) };
        let q = self.unknown(&format!("the {what}"), &v.dims);
        self.w.note(format!("the question: the {what} of {}", self.call(*a)));
        self.assume(&q, &v, "It is a rectangle.")?;
        Ok(q)
    }
    pub fn shape(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not || !t.plain() { return Ok(false) }
        if c.wh == Wh::No { return self.corner(pps, t) }
        if c.wh != Wh::Amount { return Ok(false) }
        if let Some(v) = self.w.angles.clone() {
            let third = c.verb == "be" && c.subj.iter().chain(&c.objs).any(|n| n.noun == "angle" && (n.nth == Some(3) || n.other) && n.amt == Amt::No && !n.many && n.of.is_none());
            let how = c.adj.as_ref().is_none_or(|a| ["big", "large", "wide"].contains(&a.word.as_str()) && a.deg == Deg::Plain && a.by == Amt::Ask);
            if !third || !how || !pps.is_empty() { return no("which angle is asked was not understood") }
            let Some(u) = self.b.unit("degree").first().cloned() else { return Ok(false) };
            let x = self.plus(&Val::of(int(180), v.dims.clone()), &v, -1)?;
            self.w.note("the question: the angles of a triangle are 180 degrees together".into());
            self.ask(x, Some(u), Form::Number, "");
            return Ok(true);
        }
        // "How long is one side?", of a square
        if let (Some(p), Some(s), "be") = (self.w.square.clone(), &c.subj, c.verb.as_str()) {
            let side = s.noun == "side" && (matches!(&s.amt, Amt::Num(x) if *x == int(1)) || ["the", "a", "each"].contains(&s.det.as_str()) && s.amt == Amt::No) && !s.many && s.of.is_none();
            if side && c.objs.is_empty() && pps.is_empty() && c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain && a.by == Amt::Ask) {
                if matches!(&s.amt, Amt::Num(_)) { self.w.heard.push(int(1)) }
                self.w.note("the question: a quarter of the way around the square".into());
                self.ask(p.times(&quod_num::Rat::frac(1, 4)), None, Form::Number, "");
                return Ok(true);
            }
            return no("what is asked about the square was not understood");
        }
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).collect();
        let Some(o) = all.iter().find(|n| asks(n)).copied() else { return Ok(false) };
        let word = if o.noun.is_empty() { o.of.as_ref().map_or("", |x| x.noun.as_str()) } else { &o.noun };
        let len = matches!(&o.amt, Amt::AskUnit(u) if u.dims == dim("len")) || o.amt == Amt::Ask && !o.many;
        // The way around: a fence, with "around it" or "to go all the way round it"
        let round = |n: &str| ["around", "round"].contains(&n);
        let clauses: Vec<&Clause> = [Some(c), c.to.as_deref()].into_iter().flatten().collect();
        let around = clauses.iter().any(|c| c.pps.iter().any(|p| round(&p.prep)) || c.advs.iter().any(|a| round(a)) || c.adj.as_ref().is_some_and(|a| round(&a.word)) || c.objs.iter().any(|n| round(&n.noun) || n.marks.iter().any(|m| round(m)) || n.post.iter().any(|p| round(&p.prep))));
        if ["fence", "fencing", "hedge"].contains(&word) && len && around {
            // "the path around it" is wider than the thing itself, and a gate has no fence
            let it = |n: &Np| n.pron == "it" || n.det == "the" && !n.noun.is_empty() && n.amt == Amt::No;
            let way = |n: &Np| n.noun == "way" || round(&n.noun) || n.marks.iter().any(|m| m == "way");
            let mut who = None;
            for n in clauses.iter().flat_map(|c| c.objs.iter().chain(&c.subj).chain(c.pps.iter().map(|p| &p.np))) {
                if std::ptr::eq(n, o) || way(n) || ["i", "we", "you", "he", "she", "they", "one"].contains(&n.pron.as_str()) || !n.name.is_empty() || self.b.person(&n.noun) { continue }
                if !it(n) || number_in(n) { return no("what the fence goes around was not understood") }
                who = Some(self.thing(n)?);
            }
            if o.more != 0 || self.w.lines.iter().any(|l| !matches!(l.key, Key::Attr { .. })) || !self.w.flows.is_empty() { return no("what the fence goes around was not understood") }
            pps.clear();
            let v = self.rectangle("perimeter", who)?;
            let u = self.asked_unit();
            self.ask(v, u, Form::Number, "");
            return Ok(true);
        }
        // "How many litres of water fit in it?"
        if let (Amt::AskUnit(u), "hold" | "fit" | "fit in" | "fit into" | "go into") = (&o.amt, c.verb.as_str()) { if u.dims == join(&join(&dim("len"), &dim("len"), 1), &dim("len"), 1) || u.dims == dim("vol") {
            let find = |r: &Self, w: &[&str]| -> Vec<(usize, Val)> { r.w.lines.iter().filter(|l| l.told[0] && l.lv.len() == 1).filter_map(|l| match &l.key { Key::Attr { of, what } if w.contains(&what.as_str()) => Some((*of, l.now().clone())), _ => None }).collect() };
            let ([(a, x)], [(b, y)], [(d, z)]) = (&find(self, &["length"])[..], &find(self, &["width"])[..], &find(self, &["height", "depth"])[..]) else { return Ok(false) };
            let e = &self.w.ents[*a];
            if a != b || b != d || self.w.lines.len() != 3 || !self.w.flows.is_empty() { return open("how long, how wide and how high it is was not said") }
            if !self.b.flag(&e.noun, "box") && !e.marks.iter().any(|m| m == "rectangular") || e.marks.iter().any(|m| ["triangular", "round", "circular", "oval", "curved", "irregular"].contains(&m.as_str())) { return no(format!("what form {} has was not said", self.call(*a))) }
            for n in all.iter().filter(|n| !asks(n)) { if self.thing(n)? != *a { return no("what fits in was not understood") } }
            if let Some(p) = Self::take(pps, "in into inside") { if self.thing(&p)? != *a { return no("what fits in was not understood") } }
            if !pps.is_empty() { return no("what fits in was not understood") }
            let v = x.mul(y).mul(z);
            let v = if v.dims == u.dims { v } else { Val { p: v.p.mul(&crate::solve::Poly::num(int(1000))), dims: u.dims.clone() } };
            let q = self.unknown("what fits in", &v.dims);
            self.w.note(format!("the question: the volume of {}", self.call(*a)));
            self.assume(&q, &v, "It has the form of a box, and it is measured inside.")?;
            self.ask(q, Some(u.clone()), Form::Number, "");
            return Ok(true);
        } }
        Ok(false)
    }
    /// "Two angles of a triangle are 50 degrees and 60 degrees", "a square has a perimeter of 36 cm"
    fn corner(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let (Some(s), [o], true) = (&c.subj, c.objs.as_slice(), c.modal.is_empty() && c.adj.is_none()) else { return Ok(false) };
        if !self.w.lines.is_empty() || !self.w.flows.is_empty() || t.joint { return Ok(false) }
        let angle = |u: &crate::words::Unit| u.name == "degree" || u.name == "degrees";
        if c.verb == "be" && s.noun == "angle" && matches!(&s.amt, Amt::Num(x) if *x == int(2)) && s.of.as_ref().is_some_and(|x| x.noun == "triangle" && x.det == "a" && !number_in(x)) && pps.is_empty() {
            let [a, b] = o.and.as_slice() else { return no("which angles these are was not understood") };
            let mut v = vec![];
            for n in [a, b] { let Amt::Unit(x, u) = &n.amt else { return no("which angles these are was not understood") }; if !angle(u) || !n.noun.is_empty() || n.of.is_some() { return no("which angles these are was not understood") } self.w.heard.push(x.clone()); v.push(self.told_var("an angle", &Val::of(x * &u.size, u.dims.clone()))?) }
            self.w.heard.push(int(2));
            let _: &Dims = &v[0].dims;
            let told = |n: &Np| if let Amt::Unit(x, _) = &n.amt { x.clone() } else { int(0) };
            if !(int(0) < told(a) && int(0) < told(b) && &told(a) + &told(b) < int(180)) { return no("no triangle has these angles") }
            self.w.note("two angles of a triangle".into());
            self.w.angles = Some(self.sum(&v)?);
            return Ok(true);
        }
        // Of a square
        let len = |n: &Np| matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("len")) && n.noun.is_empty() && n.of.is_none() && n.more == 0 && n.per == Per::No;
        let square = |n: &Np| n.noun == "square" && n.amt == Amt::No && n.of.is_none();
        let way = match (c.verb.as_str(), o.of.as_deref()) {
            ("have", Some(x)) if square(s) && o.noun == "perimeter" && len(x) => x.clone(),
            ("be", _) if s.noun == "perimeter" && s.of.as_deref().is_some_and(square) && len(o) => o.clone(),
            _ => return Ok(false),
        };
        self.silent(pps, t)?;
        let q = self.qty(&way)?;
        let v = self.told_var("the way around the square", &q.v)?;
        self.w.note(format!("the way around the square is {}", self.number(&v)));
        self.w.square = Some(v);
        Ok(true)
    }
}
