//! Amounts with a name, and how they are shown.
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::solve::Poly;
use crate::words::{dim, Dims, Unit};
use crate::world::*;
use quod_num::Rat;

impl Reader<'_> {
    pub fn whole(&mut self, name: &str) -> Val {
        self.w.var(name, &Dims::new(), true)
    }
    pub fn ask(&mut self, v: Val, unit: Option<Unit>, form: Form, noun: &str) {
        self.asked = true;
        self.w.asks.push(Ask { val: v, unit, form, noun: noun.into() });
    }
    /// The number that was told for this quantity
    pub fn known(&self, v: &Val) -> Option<Rat> {
        match v.p.vars().as_slice() { [x] if v.p == Poly::var(*x) => self.w.eqs.iter().find_map(|e| {
            let c = e.p.0.get(&vec![*x])?;
            let rest = e.p.add(&Poly::var(*x), &(&int(0) - c));
            Some(&(&int(0) - &rest.constant()?) / c)
        }), _ => None }
    }
    /// One quantity of which nothing is known, and not "10 more than Joy"
    fn plain(&self, v: &Val) -> bool {
        matches!(v.p.vars().as_slice(), [x] if v.p == Poly::var(*x))
    }
    pub fn number(&self, v: &Val) -> String {
        match v.p.constant().or(self.known(v)) { Some(r) => crate::say::amount(&r, &v.dims, None, &self.w.money), None if self.plain(v) => "an unknown amount".into(), None => crate::say::worth(&self.w, &v.p) }
    }
    /// What a phrase says besides its amount: "5 rows with 9 trees in each", "bags of 6"
    pub fn extras(&mut self, n: &Np, q: &Q) -> R<()> {
        if !matches!(n.amt, Amt::Num(_) | Amt::Unit(..)) { self.rels(n)? }
        let inner = n.of.as_ref().filter(|o| matches!(o.amt, Amt::Num(_) | Amt::Unit(..)) && !matches!(n.amt, Amt::Unit(..) | Amt::Part(_) | Amt::AskUnit(_)) && o.pron.is_empty() && !n.noun.is_empty() && o.det.is_empty());
        if let Some(o) = inner {
            // "pens in packs of 5": the packs hold five
            if !n.post.is_empty() { return no("what holds so many was not understood") }
            let k = if o.noun.is_empty() { if matches!(o.amt, Amt::Num(_)) { self.w.kind.clone().unwrap_or_default() } else { Kind::default() } } else { self.kind(o)? };
            let v = match &o.amt { Amt::Num(x) => Val::num(x.clone()), Amt::Unit(x, u) => Val::of(x * &u.size, u.dims.clone()), _ => return no("how much that is was not said") };
            if v.dims == dim("money") && ["note", "bill", "coin", "voucher"].contains(&n.noun.as_str()) { return Ok(()) }
            if v.dims == dim("money") || v.dims == dim("time") { return no("what is in it was not understood") }
            // "4 rows of 8 roses and 3 rows of 5 tulips": these are not the same rows
            if self.w.rates.iter().any(|r| r.per == q.kind && r.of != k && r.val.dims == v.dims && !self.covers(&r.of, &k) && !self.covers(&k, &r.of)) { return no(format!("which {} hold what was not understood", show(&q.kind, true))) }
            self.rate(k, q.kind.clone(), v)?;
        }
        for p in &n.post {
            if p.np.amt == Amt::No && p.np.size.is_none() && p.np.det != "each" && p.np.of.is_none() { continue }
            let each = p.np.per == Per::Each || p.np.post.iter().any(|x| ["in", "on"].contains(&x.prep.as_str()) && (x.np.det == "each" || x.np.det == "every" || x.np.pron == "it"));
            if p.prep != "with" || p.np.more != 0 || p.np.of.is_some() || p.np.post.iter().any(|x| x.np.det != "each" && x.np.det != "every" && x.np.pron != "it") { return no(format!("what \"{}\" adds here was not understood", p.prep)) }
            let Amt::Num(v) = &p.np.amt else { return no("how many that are was not said") };
            if !each && q.v.p.constant() != Some(Rat::one()) { return no("whether that is for each or for all is open") }
            let k = self.kind(&Np { post: vec![], per: Per::No, ..p.np.clone() })?;
            self.rate(k, q.kind.clone(), Val::num(v.clone()))?;
        }
        Ok(())
    }
    /// So many of `of` for each of `per`
    pub fn rate(&mut self, of: Kind, per: Kind, v: Val) -> R<()> {
        // Each of four brothers has the same two sisters
        if self.b.flag(&of.noun, "kin") && self.b.person(&per.noun) { return no("whether these are the same ones for all is open") }
        if let Some(r) = self.w.rates.iter().find(|r| r.of == of && r.per == per && r.val.dims == v.dims).cloned() { return self.equal(&r.val, &v) }
        self.w.note(format!("in or with one {}: {}", show(&per, false), self.much(&v, &of)));
        // The number becomes a quantity of its own, so that the page can say where it was used
        let q = self.w.var(&format!("{} for one {}", if of.noun.is_empty() { "measure".into() } else { show(&of, true) }, show(&per, false)), &v.dims, v.dims.is_empty());
        self.equal(&q, &v)?;
        self.w.rates.push(Rate { of, per, val: q, who: None, sold: false, room: false, cap: false });
        Ok(())
    }
    pub fn much(&self, v: &Val, k: &Kind) -> String {
        if k.noun.is_empty() || k.noun == "money" { return self.number(v) }
        if v.p.constant().or(self.known(v)).is_none() { return if self.plain(v) { format!("an unknown amount of {}", show(k, true)) } else { crate::say::worth(&self.w, &v.p) } }
        let one = v.p.constant().or(self.known(v)) == Some(Rat::one());
        // "24 cakes", though cake can be weighed too
        if v.dims.is_empty() && k.marks.is_empty() { return format!("{} {}", self.number(v), if one { k.noun.clone() } else { crate::refer::many_of(&k.noun) }) }
        let of = if v.dims.is_empty() || v.p.constant().is_none() { " " } else { " of " };
        format!("{}{of}{}", self.number(v), show(k, !one))
    }
    /// A told number as a quantity
    pub fn told_var(&mut self, name: &str, v: &Val) -> R<Val> {
        if v.p.constant().is_none() { return Ok(v.clone()) }
        let q = self.w.var(name, &v.dims, v.dims.is_empty());
        self.equal(&q, v)?;
        Ok(q)
    }
    /// Is an amount not yet known because it is asked?
    pub fn is_asked(&self, v: &Val) -> bool {
        v.p.vars().iter().any(|x| self.w.vars[*x].name == ASKED) || v.p == Poly::default()
    }
}
