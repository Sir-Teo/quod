//! Who and what: names, and phrases with all that belongs to them.
use super::parts::*;
use super::words::*;
use crate::lex::{int, Kind};
use crate::words::{Form, Noun};

impl<'a> Grammar<'a> {
    pub(super) fn name(&self, i: usize) -> Ways<Np> {
        let mut r = vec![];
        let Some(t) = self.t.get(i) else { return r };
        if t.k != Kind::Word || has(CLOSED, &t.w) && t.w != "will" || self.b.flag(&t.w, "when") { return r }
        let np = |j: usize, name: String| Np { name, at: (i, j), ..Np::default() };
        let title = self.b.sense(&t.w, "title");
        if title.is_some() {
            let next = self.t.get(i + 1);
            if next.is_some_and(|n| n.cap || n.w.len() == 1 && n.w != "a" || n.num().is_some() && t.cap || n.w.len() == 2 && n.w.starts_with(|c: char| c.is_ascii_digit())) {
                let mut n = np(i + 2, format!("{} {}", t.raw, self.t[i + 1].raw));
                n.noun = t.w.clone();
                r.push((n, i + 2));
            }
        }
        // "Pipe A", "tap B": one of several with the same name
        if title.is_none() && self.b.known_noun(&t.w) && self.t.get(i + 1).is_some_and(|n| n.cap && n.raw.len() == 1 && !n.first && !self.t.get(i + 2).is_some_and(|x| x.cap)) {
            let noun = t.w.clone();
            let mut n = np(i + 2, format!("{} {}", noun, self.t[i + 1].raw));
            n.noun = noun;
            r.push((n, i + 2));
        }
        if self.b.is(&t.w, "name") {
            // Mum, Grandpa, Ann
            r.push((np(i + 1, t.raw.clone()), i + 1));
            return r;
        }
        let free = !self.b.known_noun(&t.w) && self.b.verb(&t.w).is_empty() && !self.b.is(&t.w, "adv") && !self.b.is(&t.w, "adj") && !has(PREPS, &t.w) && self.b.unit(&t.w).is_empty();
        if t.cap && title.is_none() && (free || !t.first && !self.b.is(&t.w, "adv")) {
            r.push((np(i + 1, t.raw.clone()), i + 1));
            if self.t.get(i + 1).is_some_and(|n| n.cap && n.k == Kind::Word) { r.push((np(i + 2, format!("{} {}", t.raw, self.t[i + 1].raw)), i + 2)) }
        }
        r
    }
    pub fn np(&self, i: usize) -> Ways<Np> {
        if let Some(r) = self.seen.borrow().get(&i) { return r.clone() }
        if self.end(i) || !self.spend(i) { return vec![] }
        self.seen.borrow_mut().insert(i, vec![]);
        let mut r: Ways<Np> = vec![];
        let mut todo = self.owned(i);
        let mut k = 0;
        while let Some((n, j)) = todo.pop() {
            k += 1;
            if k > 300 { self.left.set(0); return vec![] }
            self.after(&n, j, &mut todo);
            let mut n = n;
            n.at = (i, j);
            if !r.contains(&(n.clone(), j)) { r.push((n, j)) }
        }
        self.seen.borrow_mut().insert(i, r.clone());
        r
    }
    /// "Tom's sister's bike": a phrase and what belongs to it
    fn owned(&self, i: usize) -> Ways<Np> {
        let mut r = self.core(i);
        let mut from = 0;
        for _ in 0..2 {
            let now = r.len();
            for k in from..now {
                let (n, j) = r[k].clone();
                if self.w(j) != "'s" || !matches!(n.amt, Amt::No) { continue }
                for (x, e) in self.head(j + 1, "the") { r.push((Np { own: Some(Box::new(n.clone())), ..x }, e)) }
                r.push((Np { own: Some(Box::new(n)), noun: "one".into(), known: true, ..Np::default() }, j + 1));
            }
            from = now;
        }
        r
    }
    /// What can stand after a determiner: "3 other red cups", "first game"
    fn head(&self, i: usize, det: &str) -> Ways<Np> {
        let mut r = vec![];
        let base = Np { det: det.into(), known: true, ..Np::default() };
        let mut j = i;
        let mut b = base.clone();
        if self.is(j, "other remaining rest") {
            b.other = true;
            if self.w(j) == "rest" { r.push((b.clone(), j + 1)); return r }
            j += 1;
        }
        // "a 15 percent tip"
        if let (Some(n), true) = (self.num(j), self.is(j + 1, "percent %")) { for ((m, x), e) in self.nouns(j + 2) { r.push((Np { amt: Amt::Part(&n / &int(100)), marks: m, noun: x.one, known: x.known, ..b.clone() }, e)) } }
        if let Some(n) = self.num(j) {
            for ((n, u), e) in self.measure(j) { r.push((Np { amt: Amt::Unit(n, u), ..b.clone() }, e)) }
            b.amt = Amt::Num(n);
            j += 1;
            if self.is(j, "other remaining") { b.other = true; j += 1 }
            r.push((b.clone(), j));
        } else if let Some(Kind::Ordinal(n)) = self.t.get(j).map(|t| t.k.clone()) {
            b.nth = Some(n);
            j += 1;
            r.push((b.clone(), j));
        } else if self.is(j, "first second third last next") {
            b.nth = Some(match self.w(j) { "first" => 1, "second" => 2, "third" => 3, "next" => 0, _ => -1 });
            j += 1;
            // "the first three marks"
            if let (Some(n), true) = (self.num(j), self.is(j - 1, "first last")) { if n > int(1) {
                let b = Np { amt: Amt::Num(n), many: true, ..b.clone() };
                r.push((b.clone(), j + 1));
                for ((m, x), e) in self.nouns(j + 1) { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) }
            } }
            if self.is(j - 1, "last first next") { for ((n, u), e) in self.measure(j) { r.push((Np { amt: Amt::Unit(n, u), ..b.clone() }, e)) } }
            r.push((b.clone(), j));
        } else if b.other { r.push((b.clone(), j)) }
        // "a 50 dollar note", "a 2 litre jug", "a 5 metre tall tree"
        if let Amt::Num(n) = &b.amt.clone() {
            for (u, k) in self.units(j) {
                let k = if self.b.sense(self.w(k), "adj").is_some_and(|s| s.get("of").is_some()) { k + 1 } else { k };
                for ((m, x), e) in self.nouns(k) { r.push((Np { amt: Amt::No, size: Some((n.clone(), u.clone())), marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) }
            }
        }
        for ((m, x), e) in self.nouns(j) { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) }
        r
    }
    /// "her brother Tim", "the baker Tom": who, and the name
    fn core(&self, i: usize) -> Ways<Np> {
        let mut r = self.kernel(i);
        let mut named = vec![];
        for (n, e) in &r {
            if !self.b.person(&n.noun) || n.many || n.amt != Amt::No || !n.name.is_empty() || n.of.is_some() || !["", "the"].contains(&n.det.as_str()) || n.own.is_none() && n.det.is_empty() { continue }
            if self.t.get(*e).is_some_and(|t| t.cap && t.k == Kind::Word) { for (x, k) in self.name(*e) { if !x.name.is_empty() && x.noun.is_empty() { named.push((Np { name: x.name, marks: vec![], ..n.clone() }, k)) } } }
        }
        r.extend(named);
        r
    }
    fn kernel(&self, i: usize) -> Ways<Np> {
        let mut r = self.name(i);
        // "After he sold some,"
        if self.w(i) == "some" && (self.end(i + 1) || self.w(i + 1) == ",") { r.push((Np { amt: Amt::Some, many: true, known: true, at: (i, i + 1), ..Np::default() }, i + 1)) }
        let Some(t) = self.t.get(i) else { return r };
        // "3 to 2", "3 to 4"; "one part syrup"
        if let Some(n) = self.num(i) {
            if self.w(i + 1) == "to" { if let Some(m) = self.num(i + 2) { r.push((Np { ratio: vec![n.clone(), m], known: true, ..Np::default() }, i + 3)) } }
            if self.is(i + 1, "part parts") { let k = if self.w(i + 2) == "of" { i + 3 } else { i + 2 }; for ((m, x), e) in self.nouns(k) { r.push((Np { ratio: vec![n.clone()], marks: m, noun: x.one, many: x.many, known: x.known, ..Np::default() }, e)) } }
        }
        if let Kind::Ratio(v) = &t.k { return vec![(Np { ratio: v.clone(), known: true, ..Np::default() }, i + 1)] }
        if self.is(i, "the a") && self.w(i + 1) == "ratio" {
            if let Some(Kind::Ratio(v)) = self.t.get(i + 2).map(|t| &t.k) { r.push((Np { noun: "ratio".into(), ratio: v.clone(), known: true, ..Np::default() }, i + 3)) }
            if let Some(m) = self.num(i + 2) { let mut v = vec![m]; let mut j = i + 3; while self.is(j, "to") || self.w(j) == ":" { let Some(m) = self.num(j + 1) else { break }; v.push(m); j += 2 } if v.len() > 1 { r.push((Np { noun: "ratio".into(), ratio: v, known: true, ..Np::default() }, j)) } }
        }
        if let Kind::Time(m, sure) = t.k { return vec![(Np { time: Some((m, sure)), known: true, ..Np::default() }, i + 1)] }
        if t.mark() { return vec![] }
        let blank = Np { known: true, ..Np::default() };
        // I, she, them, this
        if self.is(i, "i you he she it we they me him her us them there this that these those mine hers ours theirs") {
            r.push((Np { pron: t.w.clone(), ..blank.clone() }, i + 1));
        }
        if self.is(i, "my your his her its our their") {
            let own = Some(Box::new(Np { pron: t.w.clone(), ..blank.clone() }));
            for (n, e) in self.head(i + 1, "the") { r.push((Np { own: own.clone(), ..n }, e)) }
            return r;
        }
        if self.is(i, "the this that these those each every both") {
            for (n, e) in self.head(i + 1, if t.w == "every" { "each" } else { &t.w }) {
                r.push((n, e));
            }
            if self.is(i, "each both") { r.push((Np { det: t.w.clone(), ..blank.clone() }, i + 1)) }
        }
        if self.w(i) == "every" {
            for ((n, u), e) in self.measure(i + 1).into_iter().chain(self.units(i + 1).into_iter().map(|(u, e)| ((int(1), u), e))) { r.push((Np { det: "every".into(), amt: Amt::Unit(n, u), ..blank.clone() }, e)) }
        }
        if self.w(i) == "all" || self.w(i) == "both" {
            let j = if self.w(i + 1) == "of" { i + 2 } else { i + 1 };
            for (n, e) in self.owned(j) { if self.w(i + 1) != "all" && n.det != "all" { r.push((Np { det: "all".into(), ..n }, e)) } }
        }
        // "at a steady 80 km/h", "a total of 12 km"
        if self.is(i, "a an the") && self.is(i + 1, "steady constant average total further full good whole fixed") {
            let j = if self.w(i + 2) == "of" { i + 3 } else { i + 2 };
            if self.num(j).is_some() { for ((n, u), e) in self.measure(j) { r.push((Np { amt: Amt::Unit(n, u), ..blank.clone() }, e)) } }
        }
        if self.is(i, "a an the") && self.w(i + 2) == "of" && (self.b.fact(self.w(i + 1), "attr").is_some()) && self.num(i + 3).is_some() { for ((n, u), e) in self.measure(i + 3) { r.push((Np { amt: Amt::Unit(n, u), ..blank.clone() }, e)) } }
        if self.is(i, "a an") {
            for (n, e) in self.head(i + 1, "a") { if !matches!(n.amt, Amt::Num(_)) && n.nth.is_none() { r.push((n, e)) } }
        }
        // Another 5, another cup
        if self.w(i) == "another" {
            for (n, e) in self.core(i + 1).into_iter().chain(self.head(i + 1, "a")) {
                if n.pron.is_empty() && n.name.is_empty() && (n.det.is_empty() || n.det == "a") { r.push((Np { more: 1, another: true, ..n }, e)) }
            }
            return r;
        }
        // Amounts without a number
        for (words, amt) in [("how many", Amt::Ask), ("how much", Amt::Ask), ("some", Amt::Some), ("a few", Amt::Some), ("a couple of", Amt::Some), ("several", Amt::Some), ("many", Amt::Some), ("most", Amt::Some), ("more", Amt::Some), ("no", Amt::Num(int(0))), ("none", Amt::Num(int(0)))] {
            let n = words.split(' ').count();
            if !words.split(' ').enumerate().all(|(k, x)| self.is(i + k, x)) { continue }
            let mut b = Np { amt: amt.clone(), more: i8::from(words == "more"), many: words == "how many", ..blank.clone() };
            let mut j = i + n;
            if amt == Amt::Ask && self.w(j) == "times" {
                for (x, e) in self.than(j + 1) { r.push((Np { amt: Amt::AskTimes, than: x, ..blank.clone() }, e)) }
                r.push((Np { amt: Amt::AskTimes, ..blank.clone() }, j + 1));
            }
            if amt == Amt::Ask && self.w(j) == "percent" { r.push((Np { amt: Amt::AskPart(true), ..blank.clone() }, j + 1)); if self.is(j + 1, "more less fewer") { r.push((Np { amt: Amt::AskPart(true), more: if self.w(j + 1) == "more" { 1 } else { -1 }, ..blank.clone() }, j + 2)) } }
            if self.is(j, "more fewer less") && words != "more" { b.more = if self.w(j) == "more" { 1 } else { -1 }; j += 1 }
            r.push((b.clone(), j));
            for (u, e) in self.units(j) {
                let u = if amt == Amt::Ask { Amt::AskUnit(u) } else if amt == Amt::Num(int(0)) { Amt::Unit(int(0), u) } else { Amt::Some };
                let y = Np { amt: u, ..b.clone() };
                if self.is(e, "more fewer less") { r.push((Np { more: if self.w(e) == "more" { 1 } else { -1 }, ..y.clone() }, e + 1)) }
                r.push((y, e));
            }
            for ((m, x), e) in self.nouns(j) {
                let y = Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() };
                if self.is(e, "more fewer less") { r.push((Np { more: if self.w(e) == "more" { 1 } else { -1 }, ..y.clone() }, e + 1)) }
                if y.more != 0 && amt == Amt::Ask { for (z, e) in self.than(e) { r.push((Np { than: z, ..y.clone() }, e)) } }
                r.push((y, e));
            }
        }
        if self.is(i, "what which") {
            let j = i + 1;
            if self.is(j, "fraction percentage percent share proportion part") {
                let ask = Np { amt: Amt::AskPart(self.is(j, "percentage percent")), ..blank.clone() };
                // "What percentage increase is that"
                if self.is(j, "percentage percent") { for ((m, x), e) in self.nouns(j + 1) { if m.is_empty() && self.b.flag(&x.one, "shift") { r.push((Np { noun: x.one, ..ask.clone() }, e)) } } }
                r.push((ask, j + 1))
            }
            else { for ((m, x), e) in self.nouns(j) { r.push((Np { det: "which".into(), marks: m, noun: x.one, many: x.many, known: x.known, ..blank.clone() }, e)) } }
        }
        // Shares and multiples
        if let Some((p, j)) = self.part(i) {
            let b = Np { amt: Amt::Part(p.clone()), ..blank.clone() };
            r.push((b.clone(), j));
            // "25 percent off", "19% tax", "one third almonds"
            if self.w(j) == "off" { r.push((Np { noun: "discount".into(), ..b.clone() }, j + 1)) }
            for ((m, x), e) in self.nouns(j) { if x.one != "one" { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() }, e)) } }
            if self.w(j) == "of" { for (n, e) in self.np(j + 1) { r.push((Np { of: Some(Box::new(n)), ..b.clone() }, e)) } }
            else if self.is(j, "the my his her their our its that this") || self.w(i) == "half" && self.is(j, "a an") { for (n, e) in self.owned(j) { r.push((Np { of: Some(Box::new(n)), ..b.clone() }, e)) } }
            if self.is(j, "more less fewer") {
                let b = Np { more: if self.w(j) == "more" { 1 } else { -1 }, ..b.clone() };
                for (x, e) in self.than(j + 1) { r.push((Np { than: x, ..b.clone() }, e)) }
                for ((m, x), e) in self.nouns(j + 1) { for (y, e) in self.than(e) { r.push((Np { than: y, marks: m.clone(), noun: x.one.clone(), many: true, ..b.clone() }, e)) } }
            }
            if self.w(j) == "as" && self.is(j + 1, "many much") {
                let b = Np { amt: Amt::Times(p), ..blank.clone() };
                r.push((b.clone(), j + 2));
                for (x, e) in self.than(j + 2) { r.push((Np { than: x, ..b.clone() }, e)) }
                for ((m, x), e) in self.nouns(j + 2) {
                    let b = Np { marks: m, noun: x.one, many: true, known: x.known, ..b.clone() };
                    r.push((b.clone(), e));
                    for (y, e) in self.than(e) { r.push((Np { than: y, ..b.clone() }, e)) }
                }
            }
        }
        // 5, 5 more cups, 5 kg, 5 of them
        let measures = self.measure(i);
        for ((n, u), e) in measures.iter().cloned() {
            let b = Np { amt: Amt::Unit(n.clone(), u.clone()), ..blank.clone() };
            if self.is(e, "more less fewer") {
                let b = Np { more: if self.w(e) == "more" { 1 } else { -1 }, behind: true, ..b.clone() };
                r.push((b.clone(), e + 1));
                for (x, e) in self.than(e + 1) { r.push((Np { than: x, ..b.clone() }, e)) }
            }
            r.push((b, e));
        }
        if let Some(n) = self.num(i) {
            let clock = |x: &Noun| !self.b.unit(&x.one).is_empty() && self.b.flag(&x.one, "when");
            let mut b = Np { amt: Amt::Num(n.clone()), many: true, ..blank.clone() };
            let mut j = i + 1;
            for (u, k) in self.units(i + 2) { if let Some(m) = self.num(i + 1) { for ((ms, x), e) in self.nouns(k) { r.push((Np { size: Some((m.clone(), u.clone())), marks: ms, noun: x.one, known: x.known, ..b.clone() }, e)) } } }
            if self.is(j, "more less fewer other") {
                if self.w(j) == "other" { b.other = true } else { b.more = if self.w(j) == "more" { 1 } else { -1 } }
                j += 1;
            }
            r.push((b.clone(), j));
            for (x, e) in self.than(j) { if b.more != 0 { r.push((Np { than: x, ..b.clone() }, e)) } }
            for ((m, x), e) in self.nouns(j) {
                if clock(&x) { continue }
                if n.is_one() == x.many && self.b.known_noun(&x.one) && x.one != self.w(e - 1) { continue }
                let mut y = Np { marks: m, noun: x.one, many: x.many, known: x.known, ..b.clone() };
                let mut e = e;
                if b.more == 0 && self.is(e, "more less fewer") { y.more = if self.w(e) == "more" { 1 } else { -1 }; y.behind = true; e += 1 }
                // "One car in four"
                if y.more == 0 && y.of.is_none() && self.w(e) == "in" && n.is_int() { if let Some(m) = self.num(e + 1).filter(|m| n < *m) { if self.nouns(e + 2).is_empty() && self.units(e + 2).is_empty() {
                    r.push((Np { amt: Amt::Part(&n / &m), of: Some(Box::new(Np { det: "the".into(), many: true, amt: Amt::No, ..y.clone() })), ..blank.clone() }, e + 2));
                } } }
                if y.more != 0 { for (z, e) in self.than(e) { r.push((Np { than: z, ..y.clone() }, e)) } }
                r.push((y, e));
            }
        }
        // Things without an article
        if !has(CLOSED, &t.w) && t.k == Kind::Word {
            for ((m, x), e) in self.nouns(i) {
                if x.one == "one" { continue }
                let verb = !x.known && !self.b.verb(&self.t[e - 1].w).is_empty();
                if verb && !self.b.verb(&self.t[e - 1].w).iter().any(|v| v.1 == Form::Ing) { continue }
                if verb || !x.known && !x.many && i > 0 && !self.b.verb(self.w(i - 1)).is_empty() || x.many || self.b.flag(&x.one, "mass") || self.b.flag(&x.one, "bare") || self.b.flag(&x.one, "one thing") || self.b.flag(&x.one, "event") { r.push((Np { marks: m, noun: x.one, many: x.many, known: x.known, ..Np::default() }, e)) }
            }
        }
        r
    }
    /// "than Tom", "as Tom does", "than on Monday"
    pub(super) fn than(&self, i: usize) -> Vec<(Option<Box<Np>>, usize)> {
        if !self.is(i, "than as") { return vec![] }
        let mut r = vec![];
        for (n, e) in self.owned(i + 1) {
            r.push((Some(Box::new(n.clone())), e));
            if self.is(e, "does did do has had have is was are am") {
                // "as old as Eva was 2 years ago"
                if self.is(e, "had was were did") {
                    let ago = self.measure(e + 1).into_iter().filter(|(_, k)| self.is(*k, "ago earlier before")).collect::<Vec<_>>();
                    let gone = self.adv(e + 1).into_iter().find(|a| self.b.sense(&a.0, "adv").is_some_and(|s| s.has("gone") || s.has("first") || s.has("when") && !s.has("now")));
                    if !ago.is_empty() { for (m, k) in ago { r.push((Some(Box::new(Np { back: Some(Some(m)), ..n.clone() })), k + 1)) } continue }
                    // "than Max had on Monday"
                    let day = self.is(e + 1, "on in at since during") && { let k = if self.is(e + 2, "the last this") { e + 3 } else { e + 2 }; self.b.noun(self.w(k)).iter().any(|n| self.b.flag(&n.one, "when")) };
                    if day { let k = if self.is(e + 2, "the last this") { e + 4 } else { e + 3 }; r.push((Some(Box::new(Np { back: Some(None), ..n })), k)); continue }
                    if let Some(a) = gone { r.push((Some(Box::new(Np { back: Some(None), ..n })), a.1)); continue }
                }
                r.push((Some(Box::new(n.clone())), e + 1));
                // "as old as Eva is now": at that time, and not at the time of the sentence
                if self.is(e, "is are am has have") && self.is(e + 1, "now today") { r.push((Some(Box::new(Np { now: true, ..n })), e + 2)) }
            }
        }
        if self.is(i + 1, "on in yesterday") { for (p, e) in self.pp(i + 1) { r.push((Some(Box::new(Np { post: vec![p], known: true, ..Np::default() })), e)) } if self.w(i + 1) == "yesterday" { r.push((Some(Box::new(Np { noun: "yesterday".into(), ..Np::default() })), i + 2)) } }
        r
    }
    /// What can follow a phrase and belongs to it
    fn after(&self, n: &Np, j: usize, out: &mut Ways<Np>) {
        if self.end(j) || !self.spend(j) { return }
        let some = !unnumbered(n);
        let put = |x: Np, e: usize, out: &mut Ways<Np>| out.push((x, e));
        if self.w(j) == "of" && n.of.is_none() && n.pron.is_empty() && n.name.is_empty() && !matches!(n.amt, Amt::Part(_)) && n.per == Per::No {
            for (x, e) in self.np(j + 1) { put(Np { of: Some(Box::new(x)), ..n.clone() }, e, out) }
            for (x, e) in self.many(j + 1) { put(Np { of: Some(Box::new(x)), ..n.clone() }, e, out) }
        }
        // "18 out of 20 words"
        if self.w(j) == "out" && self.w(j + 1) == "of" && n.of.is_none() && matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() && n.more == 0 && self.num(j + 2).is_some() { for (x, e) in self.np(j + 2) { put(Np { of: Some(Box::new(Np { det: "the".into(), ..x })), ..n.clone() }, e, out) } }
        let open = n.per == Per::No && n.post.is_empty();
        if open && (some && n.time.is_none() || n.noun == "price") {
            if self.is(j, "each apiece") { put(Np { per: Per::Each, ..n.clone() }, j + 1, out) }
            if self.is(j, "a an per each every for") && (self.w(j) != "for" || self.is(j + 1, "every each")) {
                let k = if self.w(j) == "for" { j + 2 } else { j + 1 };
                for (u, e) in self.units(k) { put(Np { per: Per::Of(Box::new(Np { amt: Amt::Unit(int(1), u), known: true, ..Np::default() })), ..n.clone() }, e, out) }
                for ((m, x), e) in self.nouns(k) { if !x.many && x.one != "one" { put(Np { per: Per::Of(Box::new(Np { det: "each".into(), marks: m, noun: x.one, known: x.known, ..Np::default() })), ..n.clone() }, e, out) } }
                if self.is(j, "per every") || self.w(k - 1) == "every" { for ((q, u), e) in self.measure(k) { put(Np { per: Per::Of(Box::new(Np { amt: Amt::Unit(q, u), known: true, ..Np::default() })), ..n.clone() }, e, out) } }
            }
        }
        // 3 shirts at 5 euros each, a box with 12 eggs, 6 chairs in each row
        if n.pron.is_empty() && n.time.is_none() && n.post.len() < 2 && n.rel.is_empty() {
            let p = self.w(j);
            let mean = self.b.flag(&n.noun, "mean");
            if self.is(j, "for at with worth in on to into from plus including without about by near under behind") || mean && self.w(j) == "over" {
                for (x, e) in self.np(j + 1) {
                    let money = x.noun.is_empty() && (matches!(&x.amt, Amt::Unit(_, u) if u.dims.contains_key("money")) || matches!(x.amt, Amt::Num(_)) && x.per == Per::Each && x.of.is_none());
                    let good = match p {
                        "for" | "at" => money && (some || !n.noun.is_empty()),
                        "worth" => money,
                        "with" | "including" | "plus" | "without" => !n.noun.is_empty() && !unnumbered(&x) || p == "with" && x.det == "a",
                        "to" => some && (x.det == "a" || x.det == "each"),
                        _ if mean && has("over in for from", p) && matches!(x.amt, Amt::Num(_)) && !x.noun.is_empty() => true,
                        "in" | "on" => some && x.det == "each" || !n.noun.is_empty() && unnumbered(&x) && !self.b.flag(&x.noun, "when"),
                        "from" => !n.noun.is_empty() && unnumbered(&x),
                        _ => false,
                    };
                    // "The recipe for bread takes": what stands before the verb belongs to the subject
                    let good = good || has("for with at about by near under behind", p) && !n.noun.is_empty() && unnumbered(&x) && (self.aux(e) || self.b.verb(self.w(e)).iter().any(|v| matches!(v.1, Form::Third | Form::Past)));
                    if good { let mut y = n.clone(); y.post.push(Pp { prep: p.into(), np: x }); put(y, e, out) }
                }
            }
            // "Mara, 14, and Theo, 9"
            if !n.name.is_empty() && n.rel.is_empty() && (self.w(j) == "," || self.w(j) == "(") && self.num(j + 1).is_some() && (self.w(j + 2) == "," || self.w(j + 2) == ")" || self.w(j) == "," && self.end(j + 2)) {
                let age = Clause { verb: "be".into(), objs: vec![Np { amt: Amt::Num(self.num(j + 1).unwrap()), known: true, many: true, ..Np::default() }], at: (j, j + 2), ..Clause::default() };
                let end = if self.end(j + 2) { j + 2 } else { j + 3 };
                put(Np { rel: vec![age.clone()], ..n.clone() }, end, out);
                if self.w(j + 2) == "," { put(Np { rel: vec![age], ..n.clone() }, j + 2, out) }
            }
            // "A rope 18 m long"
            if n.det == "a" && n.rel.is_empty() && n.amt == Amt::No && n.post.is_empty() && !n.noun.is_empty() && self.num(j).is_some() {
                for ((x, u), e) in self.measure(j) { if let Some(s) = self.b.sense(self.w(e), "adj").filter(|s| s.get("of").is_some()) {
                    let c = Clause { verb: "be".into(), adj: Some(Adj { word: s.word.clone(), by: Amt::Unit(x, u), ..Adj::default() }), at: (j, e + 1), ..Clause::default() };
                    put(Np { rel: vec![c], ..n.clone() }, e + 1, out)
                } }
            }
            // who is 41, that costs 5 euros
            let (k, comma) = if self.w(j) == "," { (j + 1, true) } else { (j, false) };
            if self.is(k, "who which that") && n.rel.is_empty() && !matches!(n.amt, Amt::Ask) {
                for (c, e) in self.vp(k + 1, Clause { at: (k, k), ..Clause::default() }) {
                    let e = if comma && self.w(e) == "," { e + 1 } else { e };
                    let mut y = n.clone();
                    y.rel.push(c);
                    put(y, e, out);
                }
            }
        }
    }
    /// "a pen and a ruler", "18, 21 and 22 degrees"
    pub fn many(&self, i: usize) -> Ways<Np> {
        let mut r = vec![];
        let mut now: Vec<(Vec<Np>, usize)> = self.np(i).into_iter().filter(|(_, j)| self.is(*j, "and or") || self.w(*j) == ",").map(|(n, j)| (vec![n], j)).collect();
        for _ in 0..7 {
            let mut next = vec![];
            for (v, j) in now {
                let last = self.is(j, "and or") || self.w(j) == "," && self.w(j + 1) == "and";
                let k = if self.w(j) == "," && self.w(j + 1) == "and" { j + 2 } else { j + 1 };
                for (n, e) in self.np(k) {
                    let mut v = v.clone();
                    v.push(n);
                    // "5 red, 8 green and 4 blue balls": all of them are balls
                    let end = v[v.len() - 1].clone();
                    let colour = |x: &Np| self.b.is(&x.noun, "adj") && x.marks.is_empty();
                    if last && end.marks.len() == 1 && !end.noun.is_empty() && !self.b.is(&end.noun, "adj") && v[..v.len() - 1].iter().all(|x| colour(x) && matches!(x.amt, Amt::Num(_)) && x.of.is_none()) {
                        for x in &mut v { if colour(x) { x.marks = vec![std::mem::replace(&mut x.noun, end.noun.clone())]; x.known = true; x.many = true } }
                    } else if last && v.iter().any(colour) { continue }
                    // "7, 9 and 8 points": all of them are points
                    let one = v[v.len() - 1].clone();
                    if last && v[..v.len() - 1].iter().all(|x| matches!(x.amt, Amt::Num(_)) && x.noun.is_empty() && x.more == 0 && x.of.is_none() && x.per == Per::No) && matches!(one.amt, Amt::Num(_) | Amt::Unit(..)) {
                        for x in &mut v { let Amt::Num(n) = x.amt.clone() else { continue }; match &one.amt { Amt::Unit(_, u) => { x.amt = Amt::Unit(n, u.clone()); x.noun = one.noun.clone() } _ => { x.noun = one.noun.clone(); x.marks = one.marks.clone(); x.known = one.known } } }
                    }
                    if last { r.push((Np { and: v, many: true, known: true, at: (i, e), ..Np::default() }, e)) }
                    else if self.is(e, "and or") || self.w(e) == "," { next.push((v, e)) }
                }
                if !self.spend(j) { return vec![] }
            }
            now = next;
            if now.len() > 200 { self.left.set(0); return vec![] }
        }
        r
    }
}
