//! A proof file as a Lean 4 file. Every step becomes a theorem of its own, in the words of `proof/lean/Quod.lean`, which goes in
//! front, so the result needs nothing but Lean. The same as `proof/lean/judge.py`, for files that this crate has written.
use crate::term::*;
use quod_area::{pack, Pack};
use quod_num::{Int, Rat};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

const C: &str = "Quod.C";
struct Step {
    says: Term,
    /// Numbers of the suppositions it rests on
    rests: BTreeSet<usize>,
    /// The letters its theorem is about
    needs: BTreeSet<usize>,
}
#[derive(Default)]
struct Reader {
    /// Letters and words of the file with their kinds, in their order
    names: Vec<(String, String)>,
    /// The words that the file defines, with their kinds and meanings
    words: HashMap<String, (String, Term)>,
    supposed: Vec<Term>,
    steps: HashMap<String, Step>,
    out: Vec<String>,
}
/// The kind of a function's thing and of its result: (-> A B)
fn arrow(k: &str) -> (&str, &str) {
    let k = k.strip_prefix("(-> ").and_then(|k| k.strip_suffix(')')).unwrap_or("num num");
    let mut depth = 0;
    let at = k.char_indices().find(|(_, c)| { match c { '(' => depth += 1, ')' => depth -= 1, _ => {} } depth == 0 && *c == ' ' }).map_or(k.len(), |c| c.0);
    (&k[..at], k.get(at + 1..).unwrap_or("num"))
}
fn kind(k: &str) -> String { match k { "num" => C.into(), "bool" => "Prop".into(), _ => { let (a, b) = arrow(k); format!("({} → {})", kind(a), kind(b)) } } }
/// The parts of a line; what stands in brackets is one part, remarks and labels are left out
fn parts(l: &str) -> Vec<&str> {
    let l = l.split(['#', '"']).next().unwrap_or("");
    let (mut out, mut depth, mut from) = (vec![], 0, 0);
    for (k, c) in l.char_indices().chain([(l.len(), ' ')]) {
        match c { '(' => depth += 1, ')' => depth -= 1, _ => {} }
        if c == ' ' && depth == 0 { if k > from { out.push(&l[from..k]); } from = k + 1; }
    }
    out
}
impl Reader {
    fn at(&self, x: &str) -> Option<usize> { self.names.iter().position(|n| n.0 == x.trim_end_matches('\'')) }
    fn kind_of(&self, x: &str) -> &str { if let Some(w) = self.words.get(x) { return &w.0 } self.at(x).map_or("num", |k| &self.names[k].1) }
    fn free(&self, t: &Term) -> BTreeSet<usize> {
        fn go(me: &Reader, t: &Term, bound: &mut Vec<Arc<str>>, out: &mut BTreeSet<usize>) {
            match t.node() {
                Node::Number(_) => {}
                Node::Name(n) => if !bound.contains(n) { out.extend(me.at(n)) },
                Node::Apply(a, b) => { go(me, a, bound, out); go(me, b, bound, out) }
                Node::Fun(x, b) => { bound.push(x.clone()); go(me, b, bound, out); bound.pop(); }
            }
        }
        let mut out = BTreeSet::new();
        go(self, t, &mut vec![], &mut out);
        out
    }
    fn letter(&self, k: usize) -> String { format!("x_{}", self.names[k].0) }
    fn binders(&self, v: &BTreeSet<usize>) -> String { v.iter().map(|k| format!(" ({} : {})", self.letter(*k), kind(&self.names[*k].1))).collect() }
    fn kind_in(&self, t: &Term) -> String {
        match t.node() {
            Node::Number(_) => "num".into(),
            Node::Fun(x, b) => format!("(-> {} {})", self.kind_of(x), self.kind_in(b)),
            Node::Apply(f, a) if f.is("=") => format!("(-> {} bool)", self.kind_in(a)),
            Node::Apply(f, _) => arrow(&self.kind_in(f)).1.into(),
            Node::Name(n) => match &**n {
                "=>" | "&" | "|" => "(-> bool (-> bool bool))",
                "~" => "(-> bool bool)",
                "False" => "bool",
                "+" | "*" | "^" => "(-> num (-> num num))",
                "inv" => "(-> num num)",
                "Pos" | "Real" | "Nat" => "(-> num bool)",
                "the" => "(-> (-> num bool) num)",
                "<" | "<=" | "=" => "(-> num (-> num bool))",
                "all" | "some" => "(-> (-> num bool) bool)",
                n => self.kind_of(n),
            }.into(),
        }
    }
    /// The kind of the things that f is a property of
    fn of_things(&self, f: &Term) -> String { kind(arrow(&self.kind_in(f)).0) }
    /// `around`: the bound letters and their names in Lean, the innermost last
    fn text(&self, t: &Term, around: &mut Vec<(Arc<str>, String)>) -> String {
        let bound = |me: &Self, x: &Arc<str>, b: &Term, around: &mut Vec<(Arc<str>, String)>| {
            let n = format!("b{}", around.len());
            around.push((x.clone(), n.clone()));
            let s = me.text(b, around);
            around.pop();
            (format!("({n} : {})", kind(me.kind_of(x))), s)
        };
        if let Some(r) = t.as_number() { return if r.is_int() { format!("(Quod.int ({r}))") } else { format!("(Quod.frac ({}) {})", r.num(), r.den()) } }
        if let Some([a, b]) = t.of("=>") { return format!("({} → {})", self.text(a, around), self.text(b, around)) }
        for w in ["=", "+", "*"] { if let Some([a, b]) = t.of(w) { return format!("({} {w} {})", self.text(a, around), self.text(b, around)) } }
        if let Some([f]) = t.of("all") {
            return match f.node() {
                Node::Fun(x, b) => { let (b, s) = bound(self, x, b, around); format!("(∀ {b}, {s})") }
                _ => { let n = format!("b{}", around.len()); format!("(∀ ({n} : {}), {} {n})", self.of_things(f), self.text(f, around)) }
            };
        }
        match t.node() {
            Node::Apply(f, a) if f.is("some") => format!("(@Quod.some {} {})", self.of_things(a), self.text(a, around)),
            Node::Apply(f, a) if f.is("the") => format!("(@Quod.the {} _ {})", self.of_things(a), self.text(a, around)),
            Node::Apply(a, b) => format!("({} {})", self.text(a, around), self.text(b, around)),
            Node::Fun(x, b) => { let (b, s) = bound(self, x, b, around); format!("(fun {b} => {s})") }
            Node::Name(n) => {
                if let Some(b) = around.iter().rev().find(|b| b.0 == *n) { return b.1.clone() }
                match &**n {
                    "=>" => "(fun p q : Prop => p → q)".into(),
                    "+" | "*" => format!("(fun x y : {C} => x {n} y)"),
                    "~" => "Quod.not".into(), "&" => "Quod.and".into(), "|" => "Quod.or".into(), "^" => "Quod.pow".into(), "<" => "Quod.lt".into(), "<=" => "Quod.le".into(),
                    "False" | "inv" | "i" | "Pos" | "Real" | "Nat" => format!("Quod.{n}"),
                    "=" => "(fun x y => x = y)".into(),
                    "some" => format!("(@Quod.some {C})"),
                    // The words for functions and for sets, which a file never writes alone
                    "someF" => format!("(@Quod.some ({C} → {C}))"),
                    "someG" => format!("(@Quod.some ({C} → {C} → {C}))"),
                    "someS" => format!("(@Quod.some ({C} → Prop))"),
                    n if self.words.contains_key(n) => format!("w_{n}"),
                    n => format!("x_{n}"),
                }
            }
            Node::Number(_) => unreachable!(),
        }
    }
    fn plain(&self, t: &Term) -> String { self.text(t, &mut vec![]) }
    /// The theorem of a step, for its letters and suppositions
    fn call(&self, n: &str) -> String {
        let s = &self.steps[n];
        format!("(s_{n}{}{})", s.needs.iter().map(|k| format!(" {}", self.letter(*k))).collect::<String>(), s.rests.iter().map(|k| format!(" h{k}")).collect::<String>())
    }
    fn number_of(&mut self, p: &Term) -> usize { self.supposed.iter().position(|q| q.same(p)).unwrap_or_else(|| { self.supposed.push(p.clone()); self.supposed.len() - 1 }) }

    fn line(&mut self, l: &str) -> Option<()> {
        let p = parts(l);
        match p[..] {
            [] | ["quod", ..] | ["end"] => return Some(()),
            ["letter", n] => { self.names.push((n.into(), "num".into())); return Some(()) }
            ["letter", n, k] => { self.names.push((n.into(), k.into())); return Some(()) }
            ["def", n, m] => {
                let m = read(m);
                let k = self.kind_in(&m);
                self.out.push(format!("noncomputable def w_{n} : {} := {}", kind(&k), self.plain(&m)));
                self.words.insert(n.into(), (k, m));
                return Some(());
            }
            ["show", c, ..] => {
                let s = &self.steps[c];
                let list: Vec<Term> = s.rests.iter().map(|k| self.supposed[*k].clone()).collect();
                let whole = list.iter().rev().fold(s.says.clone(), |c, p| imp(p, &c));
                let inside = self.free(&whole);
                // A letter that the proof used and the statement does not know can be anything
                let given: String = s.needs.iter().map(|k| if inside.contains(k) { format!(" {}", self.letter(*k)) } else { " Classical.ofNonempty".into() }).collect();
                self.out.push(format!("\n/-- The result. -/\ntheorem shown{} : {} := s_{c}{given}\n#print axioms shown", self.binders(&inside), self.plain(&whole)));
                return Some(());
            }
            _ => {}
        }
        let (n, rule, a) = (p[0], *p.get(1)?, &p[2..]);
        let from = |me: &Self, names: &[&str]| names.iter().fold((BTreeSet::new(), BTreeSet::new()), |(mut r, mut l), n| { r.extend(&me.steps[*n].rests); l.extend(&me.steps[*n].needs); (r, l) });
        let (says, rests, mut needs, proof) = match rule {
            "as" => { let t = read(a[0]); let k = self.number_of(&t); (t, BTreeSet::from([k]), BTreeSet::new(), format!("h{k}")) }
            "im" => {
                let t = read(a[0]);
                let (mut r, l) = from(self, &a[1..2]);
                let k = self.supposed.iter().position(|q| q.same(&t)).filter(|k| r.remove(k));
                (imp(&t, &self.steps[a[1]].says), r, l, format!("fun ({} : {}) => {}", k.map_or("_".into(), |k| format!("h{k}")), self.plain(&t), self.call(a[1])))
            }
            "mp" => {
                let (r, l) = from(self, a);
                let mut t = self.steps[a[0]].says.clone();
                for _ in &a[1..] { let [_, q] = t.of("=>")?; t = q.clone(); }
                (t, r, l, a[1..].iter().fold(self.call(a[0]), |s, k| format!("{s} {}", self.call(k))))
            }
            "ge" => {
                let (r, mut l) = from(self, &a[1..2]);
                l.remove(&self.at(a[0])?);
                (all(a[0], &self.steps[a[1]].says), r, l, format!("fun ({} : {}) => {}", self.letter(self.at(a[0])?), kind(self.kind_of(a[0])), self.call(a[1])))
            }
            "sp" => {
                let (r, mut l) = from(self, &a[..1]);
                let mut t = self.steps[a[0]].says.clone();
                let mut s = self.call(a[0]);
                for x in &a[1..] {
                    let x = read(x);
                    l.extend(self.free(&x));
                    s += &format!(" {}", self.plain(&x));
                    let [f] = t.of("all")?;
                    t = f.apply(&x);
                }
                (t, r, l, s)
            }
            "rf" => { let t = read(a[0]); (eq(&t, &t), BTreeSet::new(), BTreeSet::new(), "rfl".into()) }
            "rw" => {
                let f = read(a[0]);
                let (r, mut l) = from(self, &a[1..3]);
                l.extend(self.free(&f));
                let [_, t] = self.steps[a[1]].says.of("=")?;
                (f.apply(t), r, l, format!("Quod.rw_ {} {} {}", self.plain(&f), self.call(a[1]), self.call(a[2])))
            }
            "ri" => { let (s, t) = (read(a[0]), read(a[1])); let how = self.multiplied_out(n, &s, &t); (eq(&s, &t), BTreeSet::new(), BTreeSet::new(), how) }
            "li" => {
                let q = Rat::parse(a[0])?;
                let one = &Int::from(1);
                (call("Pos", &[&number(q.clone())]), BTreeSet::new(), BTreeSet::new(), if q.is_int() { format!("Quod.li_int {}", q.num() - one) } else { format!("Quod.li_frac {} {}", q.num() - one, q.den() - one) })
            }
            "ax" => {
                let t = include_str!("../../../proof/base.txt").lines().find_map(|l| l.strip_prefix("axiom ")?.strip_prefix(a[0])?.strip_prefix(' '))?;
                // Its letters are numbers, but a statement in `either`. A question about a prime p has a number of that name
                if self.at("pa").is_none() { self.names.push(("pa".into(), "bool".into())); }
                let t = match a[0] { "either" => t.replace('p', "pa"), "complete" | "choice" => { if self.at("Pa").is_none() { self.names.push(("Pa".into(), "(-> num bool)".into())); } t.replace("(P ", "(Pa ").replace("all P", "all Pa").replace("(A ", "(Pa ").replace("all A", "all Pa") } _ => t.into() };
                // A sequence x is no number either
                let mut t = format!(" {t} ").replace('(', "( ").replace(')', " )");
                for x in ["x", "y", "z", "n", "b", "s", "u"] { if self.kind_of(x) != "num" { while t.contains(&format!(" {x} ")) { t = t.replace(&format!(" {x} "), &format!(" {x}a ")); } } }
                (read(&t), BTreeSet::new(), BTreeSet::new(), format!("Quod.ax_{}", a[0]))
            }
            "df" => {
                let word = if a[0] == "some" { format!("(@Quod.some {})", kind(a[1])) } else { self.plain(&name(a[0])) };
                let m = self.meaning(a)?;
                let s = eq(&name(match a { ["some", "(-> num bool)"] => "someS", ["some", "(-> num (-> num num))"] => "someG", ["some", k] if *k != "num" => "someF", _ => a[0] }), &m);
                self.out.push(format!("theorem s_{n} : {word} = {} := rfl", self.plain(&m)));
                self.steps.insert(n.into(), Step { says: s, rests: BTreeSet::new(), needs: BTreeSet::new() });
                return Some(());
            }
            _ => return None,
        };
        needs.extend(self.free(&says));
        let given: String = rests.iter().map(|k| format!(" (h{k} : {})", self.plain(&self.supposed[*k]))).collect();
        for k in &rests { let f = self.free(&self.supposed[*k]); needs.extend(f); }
        self.out.push(format!("theorem s_{n}{}{given} : {} := {proof}", self.binders(&needs), self.plain(&says)));
        self.steps.insert(n.into(), Step { says, rests, needs });
        Some(())
    }
    /// What a word means, in letters of this file: the lemmas are proved from these meanings
    fn meaning(&mut self, a: &[&str]) -> Option<Term> {
        if let Some(w) = self.words.get(a[0]) { return Some(w.1.clone()) }
        let mut want = |n: &str, k: &str| if self.at(n).is_none() { self.names.push((n.into(), k.into())) };
        for (n, k) in [("pa", "bool"), ("pb", "bool"), ("pc", "bool"), ("ua", "num"), ("xa", "num"), ("xb", "num"), ("na", "num"), ("ka", "num"), ("ma", "num"), ("mb", "num"), ("Pa", "(-> num bool)"), ("Fa", "(-> num num)"), ("Pf", "(-> (-> num num) bool)"), ("gq", "(-> (-> num bool) bool)"), ("gvb", "(-> num (-> num num))"), ("gvf", "(-> (-> num (-> num num)) bool)")] { want(n, k); }
        Some(read(match a {
            ["False"] => "(all pa pa)",
            ["~"] => "(fun pa (=> pa False))",
            ["&"] => "(fun pa (fun pb (all pc (=> (=> pa pb pc) pc))))",
            ["|"] => "(fun pa (fun pb (all pc (=> (=> pa pc) (=> pb pc) pc))))",
            ["some", "num"] => "(fun Pa (all pc (=> (all ua (=> (Pa ua) pc)) pc)))",
            ["some", "(-> num bool)"] => "(fun gq (all pc (=> (all Pa (=> (gq Pa) pc)) pc)))",
            ["some", "(-> num (-> num num))"] => "(fun gvf (all pc (=> (all gvb (=> (gvf gvb) pc)) pc)))",
            ["some", _] => "(fun Pf (all pc (=> (all Fa (=> (Pf Fa) pc)) pc)))",
            ["Real"] => "(fun xa (| (= xa 0) (Pos xa) (Pos (- xa))))",
            ["<"] => "(fun xa (fun xb (Pos (- xb xa))))",
            ["<="] => "(fun xa (fun xb (| (< xa xb) (= xa xb))))",
            ["Nat"] => "(fun na (all Pa (=> (Pa 0) (all ka (=> (Pa ka) (Pa (+ ka 1)))) (Pa na))))",
            _ => return None,
        }))
    }
    /// Multiplying out is a theorem about any numbers in the place of the atoms. A power and 1/q are atoms with a property
    fn multiplied_out(&mut self, n: &str, s: &Term, t: &Term) -> String {
        #[derive(Default)]
        struct Atoms { many: bool, keys: Vec<String>, values: Vec<String>, given: Vec<String>, proofs: Vec<String>, below: Vec<(Int, usize, String)> }
        fn atom(a: &mut Atoms, key: String, value: String, says: Option<(String, String)>) -> String {
            let k = a.keys.iter().position(|k| *k == key).unwrap_or_else(|| {
                let k = a.keys.len();
                a.keys.push(key);
                a.values.push(value);
                if let Some((s, p)) = says { a.given.push(s.replace("{}", &format!("a{k}"))); a.proofs.push(p); }
                k
            });
            format!("a{k}")
        }
        fn go(me: &Reader, u: &Term, a: &mut Atoms) -> String {
            if let Some(r) = u.as_number() {
                if r.is_int() { return if a.many { atom(a, format!("#{r}"), format!("(Quod.int ({r}))"), Some((format!("{{}} = ({r} : {C})"), "rfl".into()))) } else { format!("({r} : {C})") } }
                let q = r.den();
                let x = atom(a, format!("/{q}"), format!("(Quod.inv (Quod.int {q}))"), Some((format!("({q} : {C}) * {{}} = 1"), format!("(Quod.unit_ {})", q - &Int::from(1)))));
                if !a.below.iter().any(|b| b.0 == *q) { a.below.push((q.clone(), a.given.len() - 1, x.clone())); }
                return format!("(({} : {C}) * {x})", r.num());
            }
            for w in ["+", "*"] { if let Some([x, y]) = u.of(w) { let x = go(me, x, a); return format!("({x} {w} {})", go(me, y, a)) } }
            let value = me.plain(u);
            if let Some([b, e]) = u.of("^") { if let Some(e) = natural(e).filter(|e| *e <= 1000) { let b = go(me, b, a); return atom(a, value.clone(), value, Some((format!("{{}} = {b} ^ ({e} : Nat)"), format!("(Quod.pow_int _ {e})")))) } }
            atom(a, value.clone(), value, None)
        }
        fn numbers(t: &Term) -> usize { if let Node::Apply(a, b) = t.node() { numbers(a) + numbers(b) } else { t.as_number().is_some().into() } }
        // Lean compares long formulas with many numbers for minutes, and letters at once
        let mut a = Atoms { many: numbers(s) + numbers(t) > 12, ..Atoms::default() };
        let (l, r) = (go(self, s, &mut a), go(self, t, &mut a));
        let names: String = (0..a.keys.len()).map(|k| format!(" a{k}")).collect();
        let mut binders = if a.keys.is_empty() { String::new() } else { format!(" ({} : {C})", names.trim()) };
        let mut first = String::new();
        if a.below.len() > 1 {
            // Several fractions: each is so many times the one below their common denominator
            let whole = a.below.iter().fold(Int::from(1), |l, b| l.lcm(&b.0));
            let g = a.given.len();
            for (q, k, x) in &a.below { first += &format!("have e{k} : {x} = ({} : {C}) * d := Quod.part_ g{k} g{g} (by grind); ", whole.div_floor(q).0); }
            first += &format!("clear{}; ", a.below.iter().map(|b| format!(" g{}", b.1)).collect::<String>());
            binders += &format!(" (d : {C})");
            a.values.push(format!("(Quod.inv (Quod.int {whole}))"));
            a.given.push(format!("({whole} : {C}) * d = 1"));
            a.proofs.push(format!("(Quod.unit_ {})", &whole - &Int::from(1)));
        }
        let given: String = a.given.iter().enumerate().map(|(k, g)| format!(" (g{k} : {g})")).collect();
        self.out.push(format!("theorem s_{n}_out{binders}{given} : {l} = {r} := by {first}subst_vars; grind"));
        format!("s_{n}_out {} {}", a.values.join(" "), a.proofs.join(" ")).trim().to_string()
    }
}
static WORDS: Pack = pack!("../../../proof/lean/Quod.lean");
/// The Lean file for a proof file of this crate, ready to run
pub fn lean(proof: &str) -> Option<String> {
    let mut r = Reader::default();
    // The letters stand anywhere in the file, and a theorem names its letters in one order
    for l in proof.lines().filter(|l| l.starts_with("letter ")) { r.line(l)?; }
    for l in proof.lines().filter(|l| !l.starts_with("letter ")) { r.line(l)?; }
    let about: Vec<&str> = proof.lines().skip(1).map_while(|l| l.strip_prefix("# ")).collect();
    Some(format!("/-\n{}\n\nWritten by Quod. To check it: `lean THIS_FILE` with Lean 4 (tried with 4.37.1), without Mathlib. The first part gives the words their\nmeaning; what comes after it is the proof, one theorem for each step.\n-/\n\n{}\nnamespace QuodProof\nset_option linter.unusedVariables false\n\n{}\n\nend QuodProof\n", about.join("\n").replace("-/", "- /"), WORDS.text(), r.out.join("\n")))
}
