//! Writes `src/lemmas.proof`: the lemmas that the proof files use, each proved from the axioms and the lemmas above it.
//!
//!     cargo run -p quod-prove --example lemmas > crates/quod-prove/src/lemmas.proof
//!
//! The file is what counts. Both checkers and Lean read it, and a test compares it with what this program writes.
use quod_prove::logic::*;
use quod_prove::term::*;
use quod_prove::ways::Prover;
use quod_prove::write::{Book, Fact, Writer};

#[path = "growth/lemmas.rs"]
mod growth;
#[path = "growth/further.rs"]
mod further;
#[path = "growth/counting.rs"]
mod counting;

type Done = Result<Fact, ()>;
const LETTERS: &[(&str, &str)] = &[
    ("ua", ""), ("ub", ""), ("uc", ""), ("ud", ""), ("xa", ""), ("xb", ""), ("xc", ""), ("xd", ""), ("na", ""), ("nb", ""), ("ma", ""), ("mb", ""), ("ka", ""), ("kb", ""),
    ("qa", ""), ("qb", ""), ("qc", ""), ("ra", ""), ("rb", ""), ("rc", ""),
    ("pa", "bool"), ("pb", "bool"), ("pc", "bool"), ("Pa", "(-> num bool)"), ("ga", "(-> bool bool)"), ("gb", "(-> bool (-> bool bool))"), ("gc", "(-> num bool)"),
    ("gd", "(-> num (-> num bool))"), ("gq", "(-> (-> num bool) bool)"), ("gr", "(-> (-> (-> num num) bool) bool)"), ("Pf", "(-> (-> num num) bool)"), ("Fa", "(-> num num)"), ("Fb", "(-> num num)"), ("Fc", "(-> num num)"), ("Ga", "(-> num (-> num num))"), ("ea", ""), ("sa", ""), ("sb", ""), ("ta", ""),
];
/// The definitions of base.txt that are opened here
const FALSE: &str = "(all pa pa)";
const NOT: &str = "(fun pa (=> pa False))";
const AND: &str = "(fun pa (fun pb (all pc (=> (=> pa pb pc) pc))))";
const OR: &str = "(fun pa (fun pb (all pc (=> (=> pa pc) (=> pb pc) pc))))";
const SOME: &str = "(fun Pa (all pc (=> (all ua (=> (Pa ua) pc)) pc)))";
const REAL: &str = "(fun xa (| (= xa 0) (Pos xa) (Pos (- xa))))";
const LT: &str = "(fun xa (fun xb (Pos (- xb xa))))";
const LE: &str = "(fun xa (fun xb (| (< xa xb) (= xa xb))))";
const NAT: &str = "(fun na (all Pa (=> (Pa 0) (all ka (=> (Pa ka) (Pa (+ ka 1)))) (Pa na))))";
const WHOLE: &str = "(fun na (| (Nat na) (Nat (- na))))";

struct Maker {
    book: Book,
    text: String,
}
impl Maker {
    fn line(&mut self, l: &str) {
        self.book.add(l);
        self.text += &format!("{l}\n");
    }
    /// The sentence is proved from the inside: its letters and suppositions are taken off, `f` proves what is left
    fn lemma(&mut self, name: &str, says: &str, f: impl FnOnce(&mut Writer, &[Fact]) -> Done) {
        let whole = read(says);
        let mut w = Writer::new(&self.book, vec![]).unwrap();
        let (mut letters, mut given, mut rest) = (vec![], vec![], whole.clone());
        loop {
            if let Some((x, b)) = rest.binds("all") {
                letters.push((given.len(), x));
                rest = b;
            } else if let Some([p, q]) = rest.of("=>") {
                let (p, q) = (p.clone(), q.clone());
                given.push(w.rule_as(&p));
                rest = q;
            } else {
                break;
            }
        }
        let mut c = f(&mut w, &given).unwrap_or_else(|_| panic!("{name} is not proved"));
        assert!(c.says.same(&rest), "{name}: wanted {rest}\ngot {}", c.says);
        for (k, p) in given.iter().enumerate().rev() {
            for (_, x) in letters.iter().rev().filter(|l| l.0 == k + 1) { c = w.rule_ge(x, &c); }
            c = w.rule_im(&p.says, &c);
        }
        for (_, x) in letters.iter().rev().filter(|l| l.0 == 0) { c = w.rule_ge(x, &c); }
        assert!(c.says.same(&whole), "{name}: {}", c.says);
        // s12 becomes NAME12, and the last step NAME
        let last = c.id.to_string();
        let new = |p: &str| if p == last { name.to_string() } else if p.len() > 1 && p.starts_with('s') && p[1..].chars().all(|c| c.is_ascii_digit()) { format!("{name}{}", &p[1..]) } else { p.to_string() };
        let lines = w.into_lines();
        self.line("");
        self.line(&format!("# lemma {name}: {whole}"));
        for l in lines {
            let mut t = String::new();
            let mut at = 0;
            for (k, m) in l.match_indices([' ', '(', ')']) {
                t += &new(&l[at..k]);
                t += m;
                at = k + 1;
            }
            t += &new(&l[at..]);
            self.line(&t);
            // What stands behind the step that is the lemma is not needed
            if t.split(' ').next() == Some(name) { break }
        }
    }
}
/// (WORD things), from its meaning: `kind` is the letter for words of this kind
fn fold(w: &mut Writer, letter: &str, word: &str, kind: &str, meaning: &str, things: &[&Term], h: &Fact) -> Fact {
    let (d, r) = (w.rule_df(word, kind, meaning), w.rule_rf(&name(word)));
    let f = name(letter);
    let back = w.rule_rw(letter, &eq(&f, &name(word)), &d, &r);
    w.rule_rw(letter, &things.iter().fold(f, |f, x| f.apply(x)), &back, h)
}
fn unfold(w: &mut Writer, letter: &str, word: &str, kind: &str, meaning: &str, things: &[&Term], h: &Fact) -> Fact {
    let d = w.rule_df(word, kind, meaning);
    w.rule_rw(letter, &things.iter().fold(name(letter), |f, x| f.apply(x)), &d, h)
}
fn ax(w: &mut Writer, n: &str) -> Fact {
    let says = include_str!("../../../proof/base.txt").lines().find_map(|l| l.strip_prefix("axiom ")?.trim_start().strip_prefix(n)?.strip_prefix(' ')).expect("an axiom");
    // The letters of base.txt are not those of this file
    let says = says.replace("(all x ", "(all xa ").replace("(all y ", "(all xb ").replace("(all z ", "(all xc ").replace("(all n ", "(all na ").replace("(all p ", "(all pa ");
    let says: String = says.split_inclusive([' ', '(', ')']).map(|p| {
        let end = p.len() - usize::from(p.ends_with([' ', '(', ')']));
        let new = match &p[..end] { "x" => "xa", "y" => "xb", "z" => "xc", "n" => "na", "p" => "pa", "P" => "Pa", "s" => "sa", "b" => "rc", other => other };
        format!("{new}{}", &p[end..])
    }).collect();
    w.rule_ax(n, &says)
}
fn n(k: i64) -> Term { number(k) }
/// Small steps are looked for by the same program that uses the lemmas
fn by(w: &mut Writer, from: &[&Fact], goal: &Term) -> Done {
    let mut p = Prover::new(w);
    from.iter().for_each(|f| p.know(f));
    p.solve(goal).ok_or_else(|| eprintln!("no way to {goal} from {:?}", from.iter().map(|f| f.says.to_string()).collect::<Vec<_>>()))
}

// A proof by induction over `na`: the property as a function, its beginning, its step
fn induct(w: &mut Writer, p: &Term, t: &Term, h: &Fact, zero: &Fact, step: impl FnOnce(&mut Writer, &Fact, &Fact) -> Done) -> Done {
    let k = name("ka");
    let s = w.suppose::<()>(&nat(&k), |w, h| w.suppose(&p.apply(&k), |w, i| step(w, h, i)))?;
    let s = w.rule_ge("ka", &s);
    let f = w.lemma("induct", &[p], &[zero, &s]);
    let f = w.rule_sp(&f, &[t]);
    Ok(w.rule_mp(&f, &[h]))
}
fn main() { print!("{}", make()) }

pub fn make() -> String {
    let mut m = Maker { book: Book::read(""), text: String::from("quod proof 1\n# The lemmas that proof files of Quod use. Written by examples/lemmas.rs; every file takes the ones it needs.\n") };
    for (x, k) in LETTERS { m.line(format!("letter {x} {k}").trim_end()); }
    logic(&mut m);
    signs(&mut m);
    naturals(&mut m);
    wholes(&mut m);
    gaps(&mut m);
    primes(&mut m);
    orders(&mut m);
    powers(&mut m);
    limits(&mut m);
    fractions(&mut m);
    growth::growth(&mut m);
    further::further(&mut m);
    counting::counting(&mut m);
    m.text + "show wholeRest\nshow euclid\nend\n"
}

fn logic(m: &mut Maker) {
    let [pa, pb, pc] = ["pa", "pb", "pc"].map(name);
    m.lemma("andMake", "(all pa (all pb (=> pa pb (& pa pb))))", |w, g| {
        let f = w.suppose::<()>(&imp(&name("pa"), &imp(&name("pb"), &name("pc"))), |w, h| Ok(w.rule_mp(h, &[&g[0], &g[1]])))?;
        let f = w.rule_ge("pc", &f);
        Ok(fold(w, "gb", "&", "", AND, &[&name("pa"), &name("pb")], &f))
    });
    for (n, k) in [("andLeft", 0), ("andRight", 1)] {
        m.lemma(n, &format!("(all pa (all pb (=> (& pa pb) {})))", ["pa", "pb"][k]), |w, g| {
            let (pa, pb) = (name("pa"), name("pb"));
            let u = unfold(w, "gb", "&", "", AND, &[&pa, &pb], &g[0]);
            let r = [&pa, &pb][k];
            let u = w.rule_sp(&u, &[r]);
            let f = w.suppose::<()>(&pa, |w, a| w.suppose(&pb, |_, b| Ok([a, b][k].clone())))?;
            Ok(w.rule_mp(&u, &[&f]))
        });
    }
    for (n, k) in [("orLeft", 0), ("orRight", 1)] {
        m.lemma(n, &format!("(all pa (all pb (=> {} (| pa pb))))", ["pa", "pb"][k]), |w, g| {
            let (pa, pb, pc) = (name("pa"), name("pb"), name("pc"));
            let f = w.suppose::<()>(&imp(&pa, &pc), |w, a| w.suppose(&imp(&pb, &pc), |w, b| Ok(w.rule_mp([a, b][k], &[&g[0]]))))?;
            let f = w.rule_ge("pc", &f);
            Ok(fold(w, "gb", "|", "", OR, &[&pa, &pb], &f))
        });
    }
    m.lemma("orCases", "(all pa (all pb (all pc (=> (| pa pb) (=> pa pc) (=> pb pc) pc))))", |w, g| {
        let u = unfold(w, "gb", "|", "", OR, &[&pa, &pb], &g[0]);
        let u = w.rule_sp(&u, &[&pc]);
        Ok(w.rule_mp(&u, &[&g[1], &g[2]]))
    });
    m.lemma("notMake", "(all pa (=> (=> pa False) (~ pa)))", |w, g| Ok(fold(w, "ga", "~", "", NOT, &[&name("pa")], &g[0])));
    m.lemma("falseAny", "(all pa (=> False pa))", |w, g| {
        let d = w.rule_df("False", "", FALSE);
        let u = w.rule_rw("pb", &name("pb"), &d, &g[0]);
        Ok(w.rule_sp(&u, &[&name("pa")]))
    });
    m.lemma("clash", "(all pa (all pb (=> pa (~ pa) pb)))", |w, g| {
        let u = unfold(w, "ga", "~", "", NOT, &[&name("pa")], &g[1]);
        let f = w.rule_mp(&u, &[&g[0]]);
        Ok(w.anything(&f, &name("pb")))
    });
    m.lemma("eitherWay", "(all pa (| pa (~ pa)))", |w, _| { let e = ax(w, "either"); Ok(w.rule_sp(&e, &[&name("pa")])) });
    m.lemma("contrary", "(all pa (=> (=> (~ pa) False) pa))", |w, g| {
        let e = ax(w, "either");
        let pa = name("pa");
        let e = w.rule_sp(&e, &[&pa]);
        w.cases(&e, &pa, |_, h| Ok(h.clone()), |w, h| { let f = w.rule_mp(&g[0], &[h]); Ok(w.anything(&f, &pa)) })
    });
    m.lemma("someMake", "(all Pa (all xa (=> (Pa xa) (some ua (Pa ua)))))", |w, g| {
        let (p, xa) = (name("Pa"), name("xa"));
        let f = w.suppose::<()>(&read("(all ua (=> (Pa ua) pc))"), |w, h| { let u = w.rule_sp(h, &[&xa]); Ok(w.rule_mp(&u, &[&g[0]])) })?;
        let f = w.rule_ge("pc", &f);
        Ok(fold(w, "gq", "some", "num", SOME, &[&p], &f))
    });
    m.lemma("someUse", "(all Pa (all pa (=> (some ua (Pa ua)) (all ua (=> (Pa ua) pa)) pa)))", |w, g| {
        let u = unfold(w, "gq", "some", "num", SOME, &[&name("Pa")], &g[0]);
        let u = w.rule_sp(&u, &[&name("pa")]);
        Ok(w.rule_mp(&u, &[&g[1]]))
    });
}

fn signs(m: &mut Maker) {
    let (a, b) = (name("xa"), name("xb"));
    m.lemma("posZero", "(~ (Pos 0))", |w, _| Ok(ax(w, "pos_zero")));
    m.lemma("posAdd", "(all xa (all xb (=> (Pos xa) (Pos xb) (Pos (+ xa xb)))))", |w, g| { let f = ax(w, "pos_add"); let f = w.rule_sp(&f, &[&a, &b]); Ok(w.rule_mp(&f, &[&g[0], &g[1]])) });
    m.lemma("posMul", "(all xa (all xb (=> (Pos xa) (Pos xb) (Pos (* xa xb)))))", |w, g| { let f = ax(w, "pos_mul"); let f = w.rule_sp(&f, &[&a, &b]); Ok(w.rule_mp(&f, &[&g[0], &g[1]])) });
    m.lemma("posNotZero", "(all xa (=> (Pos xa) (~ (= xa 0))))", |w, g| w.deny(&zero(&a), |w, h| {
        let f = w.replaced(h, &g[0]);
        let z = ax(w, "pos_zero");
        Ok(w.clash(&f, &z, &name("False")))
    }));
    m.lemma("posClash", "(all xa (=> (Pos xa) (Pos (- xa)) False))", |w, g| {
        let f = w.lemma("posAdd", &[&a, &neg(&a)], &[&g[0], &g[1]]);
        let f = w.recast("Pos", &f, &n(0));
        let z = ax(w, "pos_zero");
        Ok(w.clash(&f, &z, &name("False")))
    });
    m.lemma("negNotZero", "(all xa (=> (Pos (- xa)) (~ (= xa 0))))", |w, g| w.deny(&zero(&a), |w, h| {
        let f = w.replaced(h, &g[0]);
        let f = w.recast("Pos", &f, &n(0));
        let z = ax(w, "pos_zero");
        Ok(w.clash(&f, &z, &name("False")))
    }));
    m.lemma("realMake", "(all xa (=> (| (= xa 0) (Pos xa) (Pos (- xa))) (Real xa)))", |w, g| Ok(fold(w, "gc", "Real", "", REAL, &[&a], &g[0])));
    m.lemma("realUse", "(all xa (=> (Real xa) (| (= xa 0) (Pos xa) (Pos (- xa)))))", |w, g| Ok(unfold(w, "gc", "Real", "", REAL, &[&a], &g[0])));
    m.lemma("posReal", "(all xa (=> (Pos xa) (Real xa)))", |w, g| { let f = w.left(&g[0], &pos(&neg(&a))); let f = w.right(&zero(&a), &f); Ok(w.lemma("realMake", &[&a], &[&f])) });
    m.lemma("negReal", "(all xa (=> (Pos (- xa)) (Real xa)))", |w, g| { let f = w.right(&pos(&a), &g[0]); let f = w.right(&zero(&a), &f); Ok(w.lemma("realMake", &[&a], &[&f])) });
    m.lemma("zeroReal", "(all xa (=> (= xa 0) (Real xa)))", |w, g| { let f = w.left(&g[0], &or(&pos(&a), &pos(&neg(&a)))); Ok(w.lemma("realMake", &[&a], &[&f])) });
    m.lemma("realZero", "(Real 0)", |w, _| { let f = w.rule_rf(&n(0)); Ok(w.lemma("zeroReal", &[&n(0)], &[&f])) });
    m.lemma("realNeg", "(all xa (=> (Real xa) (Real (- xa))))", |w, g| {
        let goal = real(&neg(&a));
        let f = w.lemma("realUse", &[&a], &[&g[0]]);
        w.cases(&f, &goal, |w, h| {
            let r = w.rule_ri(&neg(&a), &times(&n(-1), &a));
            let r = w.rule_rw("ua", &eq(&neg(&a), &times(&n(-1), &name("ua"))), h, &r);
            let z = w.rule_ri(&times(&n(-1), &n(0)), &n(0));
            let r = w.rule_rw("ua", &eq(&neg(&a), &name("ua")), &z, &r);
            Ok(w.lemma("zeroReal", &[&neg(&a)], &[&r]))
        }, |w, h| w.cases(h, &goal, |w, h| {
            let f = w.recast("Pos", h, &neg(&neg(&a)));
            Ok(w.lemma("negReal", &[&neg(&a)], &[&f]))
        }, |w, h| Ok(w.lemma("posReal", &[&neg(&a)], &[h]))))
    });
    m.lemma("realAdd", "(all xa (all xb (=> (Real xa) (Real xb) (Real (+ xa xb)))))", |w, g| { let f = ax(w, "real_add"); let f = w.rule_sp(&f, &[&a, &b]); Ok(w.rule_mp(&f, &[&g[0], &g[1]])) });
    m.lemma("realInv", "(all xa (=> (~ (= xa 0)) (Real xa) (Real (inv xa))))", |w, g| { let f = ax(w, "real_inv"); let f = w.rule_sp(&f, &[&a]); Ok(w.rule_mp(&f, &[&g[0], &g[1]])) });
    m.lemma("mulZero", "(all xa (all xb (=> (= xa 0) (= (* xa xb) 0))))", |w, g| {
        let r = w.rule_rf(&times(&a, &b));
        let r = w.rule_rw("ua", &eq(&times(&a, &b), &times(&name("ua"), &b)), &g[0], &r);
        let z = w.rule_ri(&times(&n(0), &b), &n(0));
        Ok(w.rule_rw("ua", &eq(&times(&a, &b), &name("ua")), &z, &r))
    });
    m.lemma("realMul", "(all xa (all xb (=> (Real xa) (Real xb) (Real (* xa xb)))))", |w, g| {
        let p = times(&a, &b);
        let goal = real(&p);
        let (f, h) = (w.lemma("realUse", &[&a], &[&g[0]]), w.lemma("realUse", &[&b], &[&g[1]]));
        w.cases(&f, &goal, |w, z| { let f = w.lemma("mulZero", &[&a, &b], &[z]); Ok(w.lemma("zeroReal", &[&p], &[&f])) }, |w, s| {
            w.cases(&h, &goal, |w, z| {
                let f = w.lemma("mulZero", &[&b, &a], &[z]);
                let e = w.rule_ri(&times(&b, &a), &p);
                let f = w.rule_rw("ua", &zero(&name("ua")), &e, &f);
                Ok(w.lemma("zeroReal", &[&p], &[&f]))
            }, |w, t| {
                let one = |w: &mut Writer, x: &Fact, y: &Fact, same: bool| {
                    let [s, t] = [x, y].map(|f| f.says.of::<1>("Pos").unwrap()[0].clone());
                    let f = w.lemma("posMul", &[&s, &t], &[x, y]);
                    let f = w.recast("Pos", &f, &if same { p.clone() } else { neg(&p) });
                    Ok(w.lemma(if same { "posReal" } else { "negReal" }, &[&p], &[&f]))
                };
                w.cases(s, &goal, |w, x| w.cases(t, &goal, |w, y| one(w, x, y, true), |w, y| one(w, x, y, false)), |w, x| w.cases(t, &goal, |w, y| one(w, x, y, false), |w, y| one(w, x, y, true)))
            })
        })
    });
    m.lemma("ltMake", "(all xa (all xb (=> (Pos (- xb xa)) (< xa xb))))", |w, g| Ok(fold(w, "gd", "<", "", LT, &[&a, &b], &g[0])));
    m.lemma("ltUse", "(all xa (all xb (=> (< xa xb) (Pos (- xb xa)))))", |w, g| Ok(unfold(w, "gd", "<", "", LT, &[&a, &b], &g[0])));
    m.lemma("ltLe", "(all xa (all xb (=> (< xa xb) (<= xa xb))))", |w, g| { let f = w.left(&g[0], &eq(&a, &b)); Ok(fold(w, "gd", "<=", "", LE, &[&a, &b], &f)) });
    m.lemma("eqLe", "(all xa (all xb (=> (= xa xb) (<= xa xb))))", |w, g| { let f = w.right(&lt(&a, &b), &g[0]); Ok(fold(w, "gd", "<=", "", LE, &[&a, &b], &f)) });
    m.lemma("leCases", "(all xa (all xb (=> (<= xa xb) (| (< xa xb) (= xa xb)))))", |w, g| Ok(unfold(w, "gd", "<=", "", LE, &[&a, &b], &g[0])));
    // 0 <= x as a statement about one number
    m.lemma("posNn", "(all xa (=> (Pos xa) (<= 0 xa)))", |w, g| { let f = w.recast("Pos", &g[0], &minus(&a, &n(0))); let f = w.lemma("ltMake", &[&n(0), &a], &[&f]); Ok(w.lemma("ltLe", &[&n(0), &a], &[&f])) });
    m.lemma("nnZero", "(<= 0 0)", |w, _| { let f = w.rule_rf(&n(0)); Ok(w.lemma("eqLe", &[&n(0), &n(0)], &[&f])) });
    m.lemma("zeroNn", "(all xa (=> (= xa 0) (<= 0 xa)))", |w, g| { let f = w.turned(&g[0]); Ok(w.lemma("eqLe", &[&n(0), &a], &[&f])) });
    m.lemma("nnCases", "(all xa (=> (<= 0 xa) (| (Pos xa) (= xa 0))))", |w, g| {
        let f = w.lemma("leCases", &[&n(0), &a], &[&g[0]]);
        let goal = or(&pos(&a), &zero(&a));
        w.cases(&f, &goal, |w, h| { let f = w.lemma("ltUse", &[&n(0), &a], &[h]); let f = w.recast("Pos", &f, &a); Ok(w.left(&f, &zero(&a))) }, |w, h| { let f = w.turned(h); Ok(w.right(&pos(&a), &f)) })
    });
    m.lemma("leMake", "(all xa (all xb (=> (<= 0 (- xb xa)) (<= xa xb))))", |w, g| {
        let d = minus(&b, &a);
        let f = w.lemma("nnCases", &[&d], &[&g[0]]);
        w.cases(&f, &le(&a, &b), |w, h| { let f = w.lemma("ltMake", &[&a, &b], &[h]); Ok(w.lemma("ltLe", &[&a, &b], &[&f])) }, |w, h| {
            let r = w.rule_ri(&b, &plus(&a, &d));
            let r = w.rule_rw("ua", &eq(&b, &plus(&a, &name("ua"))), h, &r);
            let z = w.rule_ri(&plus(&a, &n(0)), &a);
            let r = w.rule_rw("ua", &eq(&b, &name("ua")), &z, &r);
            let r = w.turned(&r);
            Ok(w.lemma("eqLe", &[&a, &b], &[&r]))
        })
    });
    m.lemma("subZero", "(all xa (all xb (=> (= xa xb) (= (- xa xb) 0))))", |w, g| {
        let r = w.rule_rf(&minus(&a, &b));
        let r = w.rule_rw("ua", &eq(&minus(&a, &b), &minus(&name("ua"), &b)), &g[0], &r);
        let z = w.rule_ri(&minus(&b, &b), &n(0));
        Ok(w.rule_rw("ua", &eq(&minus(&a, &b), &name("ua")), &z, &r))
    });
    m.lemma("zeroSub", "(all xa (all xb (=> (= (- xa xb) 0) (= xa xb))))", |w, g| {
        let r = w.rule_ri(&a, &plus(&b, &minus(&a, &b)));
        let r = w.rule_rw("ua", &eq(&a, &plus(&b, &name("ua"))), &g[0], &r);
        let z = w.rule_ri(&plus(&b, &n(0)), &b);
        Ok(w.rule_rw("ua", &eq(&a, &name("ua")), &z, &r))
    });
    m.lemma("leUse", "(all xa (all xb (=> (<= xa xb) (<= 0 (- xb xa)))))", |w, g| {
        let f = w.lemma("leCases", &[&a, &b], &[&g[0]]);
        let d = minus(&b, &a);
        w.cases(&f, &nn(&d), |w, h| { let f = w.lemma("ltUse", &[&a, &b], &[h]); Ok(w.lemma("posNn", &[&d], &[&f])) }, |w, h| {
            let f = w.turned(h);
            let f = w.lemma("subZero", &[&b, &a], &[&f]);
            Ok(w.lemma("zeroNn", &[&d], &[&f]))
        })
    });
    m.lemma("nnReal", "(all xa (=> (<= 0 xa) (Real xa)))", |w, g| { let f = w.lemma("nnCases", &[&a], &[&g[0]]); w.cases(&f, &real(&a), |w, h| Ok(w.lemma("posReal", &[&a], &[h])), |w, h| Ok(w.lemma("zeroReal", &[&a], &[h]))) });
    m.lemma("posNnAdd", "(all xa (all xb (=> (Pos xa) (<= 0 xb) (Pos (+ xa xb)))))", |w, g| {
        let f = w.lemma("nnCases", &[&b], &[&g[1]]);
        w.cases(&f, &pos(&plus(&a, &b)), |w, h| Ok(w.lemma("posAdd", &[&a, &b], &[&g[0], h])), |w, h| {
            let f = w.recast("Pos", &g[0], &plus(&a, &n(0)));
            let z = w.turned(h);
            Ok(w.rule_rw("ua", &pos(&plus(&a, &name("ua"))), &z, &f))
        })
    });
    m.lemma("nnAdd", "(all xa (all xb (=> (<= 0 xa) (<= 0 xb) (<= 0 (+ xa xb)))))", |w, g| {
        let f = w.lemma("nnCases", &[&a], &[&g[0]]);
        w.cases(&f, &nn(&plus(&a, &b)), |w, h| { let f = w.lemma("posNnAdd", &[&a, &b], &[h, &g[1]]); Ok(w.lemma("posNn", &[&plus(&a, &b)], &[&f])) }, |w, h| {
            let f = w.recast("0<=", &g[1], &plus(&n(0), &b));
            let z = w.turned(h);
            Ok(w.rule_rw("ua", &nn(&plus(&name("ua"), &b)), &z, &f))
        })
    });
    m.lemma("nnMul", "(all xa (all xb (=> (<= 0 xa) (<= 0 xb) (<= 0 (* xa xb)))))", |w, g| {
        let p = times(&a, &b);
        let (f, h) = (w.lemma("nnCases", &[&a], &[&g[0]]), w.lemma("nnCases", &[&b], &[&g[1]]));
        w.cases(&f, &nn(&p), |w, x| w.cases(&h, &nn(&p), |w, y| { let f = w.lemma("posMul", &[&a, &b], &[x, y]); Ok(w.lemma("posNn", &[&p], &[&f])) }, |w, y| {
            let f = w.lemma("mulZero", &[&b, &a], &[y]);
            let e = w.rule_ri(&times(&b, &a), &p);
            let f = w.rule_rw("ua", &zero(&name("ua")), &e, &f);
            Ok(w.lemma("zeroNn", &[&p], &[&f]))
        }), |w, x| { let f = w.lemma("mulZero", &[&a, &b], &[x]); Ok(w.lemma("zeroNn", &[&p], &[&f])) })
    });
    m.lemma("nnSquare", "(all xa (=> (Real xa) (<= 0 (* xa xa))))", |w, g| {
        let s = times(&a, &a);
        let f = w.lemma("realUse", &[&a], &[&g[0]]);
        w.cases(&f, &nn(&s), |w, h| { let f = w.lemma("mulZero", &[&a, &a], &[h]); Ok(w.lemma("zeroNn", &[&s], &[&f])) }, |w, h| w.cases(h, &nn(&s), |w, h| {
            let f = w.lemma("posMul", &[&a, &a], &[h, h]);
            Ok(w.lemma("posNn", &[&s], &[&f]))
        }, |w, h| {
            let f = w.lemma("posMul", &[&neg(&a), &neg(&a)], &[h, h]);
            let f = w.recast("Pos", &f, &s);
            Ok(w.lemma("posNn", &[&s], &[&f]))
        }))
    });
    m.lemma("nnClash", "(all xa (=> (<= 0 xa) (Pos (- xa)) False))", |w, g| {
        let f = w.lemma("posNnAdd", &[&neg(&a), &a], &[&g[1], &g[0]]);
        let f = w.recast("Pos", &f, &n(0));
        let z = ax(w, "pos_zero");
        Ok(w.clash(&f, &z, &name("False")))
    });
    m.lemma("signs", "(all xa (=> (Real xa) (| (<= 0 xa) (Pos (- xa)))))", |w, g| {
        let goal = or(&nn(&a), &pos(&neg(&a)));
        let f = w.lemma("realUse", &[&a], &[&g[0]]);
        w.cases(&f, &goal, |w, h| { let f = w.lemma("zeroNn", &[&a], &[h]); Ok(w.left(&f, &pos(&neg(&a)))) }, |w, h| w.cases(h, &goal, |w, h| { let f = w.lemma("posNn", &[&a], &[h]); Ok(w.left(&f, &pos(&neg(&a)))) }, |w, h| Ok(w.right(&nn(&a), h))))
    });
    m.lemma("nnBoth", "(all xa (=> (<= 0 xa) (<= 0 (- xa)) (= xa 0)))", |w, g| {
        let f = w.lemma("nnCases", &[&neg(&a)], &[&g[1]]);
        w.cases(&f, &zero(&a), |w, h| { let f = w.lemma("nnClash", &[&a], &[&g[0], h]); Ok(w.anything(&f, &zero(&a))) }, |w, h| {
            let r = w.rule_ri(&a, &times(&n(-1), &neg(&a)));
            let r = w.rule_rw("ua", &eq(&a, &times(&n(-1), &name("ua"))), h, &r);
            let z = w.rule_ri(&times(&n(-1), &n(0)), &n(0));
            Ok(w.rule_rw("ua", &eq(&a, &name("ua")), &z, &r))
        })
    });
    m.lemma("inverse", "(all xa (=> (~ (= xa 0)) (= (* xa (inv xa)) 1)))", |w, g| { let f = ax(w, "inverse"); let f = w.rule_sp(&f, &[&a]); Ok(w.rule_mp(&f, &[&g[0]])) });
    m.lemma("cancel", "(all xa (all xb (=> (~ (= xa 0)) (= (* xa xb) 0) (= xb 0))))", |w, g| {
        let e = w.lemma("inverse", &[&a], &[&g[0]]);
        let i = inv(&a);
        let r = w.rule_ri(&b, &plus(&times(&times(&a, &b), &i), &times(&b, &minus(&n(1), &times(&a, &i)))));
        let r = w.rule_rw("ua", &eq(&b, &plus(&times(&times(&a, &b), &i), &times(&b, &minus(&n(1), &name("ua"))))), &e, &r);
        let r = w.rule_rw("ua", &eq(&b, &plus(&times(&name("ua"), &i), &times(&b, &minus(&n(1), &n(1))))), &g[1], &r);
        let z = w.rule_ri(&plus(&times(&n(0), &i), &times(&b, &minus(&n(1), &n(1)))), &n(0));
        Ok(w.rule_rw("ua", &eq(&b, &name("ua")), &z, &r))
    });
    m.lemma("productZero", "(all xa (all xb (=> (= (* xa xb) 0) (| (= xa 0) (= xb 0)))))", |w, g| {
        let e = ax(w, "either");
        let e = w.rule_sp(&e, &[&zero(&a)]);
        w.cases(&e, &or(&zero(&a), &zero(&b)), |w, h| Ok(w.left(h, &zero(&b))), |w, h| { let f = w.lemma("cancel", &[&a, &b], &[h, &g[0]]); Ok(w.right(&zero(&a), &f)) })
    });
    m.lemma("mulNotZero", "(all xa (all xb (=> (~ (= xa 0)) (~ (= xb 0)) (~ (= (* xa xb) 0)))))", |w, g| {
        w.deny(&zero(&times(&a, &b)), |w, h| { let f = w.lemma("cancel", &[&a, &b], &[&g[0], h]); Ok(w.clash(&f, &g[1], &name("False"))) })
    });
    m.lemma("oneNotZero", "(~ (= 1 0))", |w, _| { let f = w.rule_li(&1.into()); Ok(w.lemma("posNotZero", &[&n(1)], &[&f])) });
    m.lemma("invNotZero", "(all xa (=> (~ (= xa 0)) (~ (= (inv xa) 0))))", |w, g| {
        let i = inv(&a);
        w.deny(&zero(&i), |w, h| {
            let e = w.lemma("inverse", &[&a], &[&g[0]]);
            let f = w.lemma("mulZero", &[&i, &a], &[h]);
            let c = w.rule_ri(&times(&i, &a), &times(&a, &i));
            let f = w.rule_rw("ua", &zero(&name("ua")), &c, &f);
            let f = w.rule_rw("ua", &zero(&name("ua")), &e, &f);
            let o = w.lemma("oneNotZero", &[], &[]);
            Ok(w.clash(&f, &o, &name("False")))
        })
    });
    m.lemma("invIs", "(all xa (all xb (=> (~ (= xa 0)) (= (* xa xb) 1) (= xb (inv xa)))))", |w, g| {
        let i = inv(&a);
        let e = w.lemma("inverse", &[&a], &[&g[0]]);
        // b = b (a 1/a) + ... = (a b) 1/a
        let r = w.rule_ri(&b, &plus(&times(&times(&a, &b), &i), &times(&b, &minus(&n(1), &times(&a, &i)))));
        let r = w.rule_rw("ua", &eq(&b, &plus(&times(&times(&a, &b), &i), &times(&b, &minus(&n(1), &name("ua"))))), &e, &r);
        let r = w.rule_rw("ua", &eq(&b, &plus(&times(&name("ua"), &i), &times(&b, &minus(&n(1), &n(1))))), &g[1], &r);
        let z = w.rule_ri(&plus(&times(&n(1), &i), &times(&b, &minus(&n(1), &n(1)))), &i);
        Ok(w.rule_rw("ua", &eq(&b, &name("ua")), &z, &r))
    });
    m.lemma("posInv", "(all xa (=> (Pos xa) (Pos (inv xa))))", |w, g| {
        let i = inv(&a);
        let z = w.lemma("posNotZero", &[&a], &[&g[0]]);
        let r = w.lemma("posReal", &[&a], &[&g[0]]);
        let r = w.lemma("realInv", &[&a], &[&z, &r]);
        let f = w.lemma("realUse", &[&i], &[&r]);
        let goal = pos(&i);
        w.cases(&f, &goal, |w, h| { let f = w.lemma("invNotZero", &[&a], &[&z]); Ok(w.clash(h, &f, &goal)) }, |w, h| w.cases(h, &goal, |_, h| Ok(h.clone()), |w, h| {
            let e = w.lemma("inverse", &[&a], &[&z]);
            let f = w.lemma("posMul", &[&a, &neg(&i)], &[&g[0], h]);
            let f = w.recast("Pos", &f, &neg(&times(&a, &i)));
            let f = w.rule_rw("ua", &pos(&neg(&name("ua"))), &e, &f);
            let o = w.rule_li(&1.into());
            let f = w.lemma("posClash", &[&n(1)], &[&o, &f]);
            Ok(w.anything(&f, &goal))
        }))
    });
    m.lemma("posDivide", "(all xa (all xb (=> (Pos xa) (Pos (* xa xb)) (Pos xb))))", |w, g| {
        let i = inv(&a);
        let z = w.lemma("posNotZero", &[&a], &[&g[0]]);
        let e = w.lemma("inverse", &[&a], &[&z]);
        let f = w.lemma("posInv", &[&a], &[&g[0]]);
        let f = w.lemma("posMul", &[&i, &times(&a, &b)], &[&f, &g[1]]);
        let f = w.recast("Pos", &f, &times(&times(&a, &i), &b));
        let f = w.rule_rw("ua", &pos(&times(&name("ua"), &b)), &e, &f);
        Ok(w.recast("Pos", &f, &b))
    });
    m.lemma("nnContrary", "(all xa (=> (Real xa) (=> (Pos (- xa)) False) (<= 0 xa)))", |w, g| {
        let f = w.lemma("signs", &[&a], &[&g[0]]);
        w.cases(&f, &nn(&a), |_, h| Ok(h.clone()), |w, h| { let f = w.rule_mp(&g[1], &[h]); Ok(w.anything(&f, &nn(&a))) })
    });
    m.lemma("posContrary", "(all xa (=> (Real xa) (=> (<= 0 (- xa)) False) (Pos xa)))", |w, g| {
        let f = w.lemma("realNeg", &[&a], &[&g[0]]);
        let f = w.lemma("signs", &[&neg(&a)], &[&f]);
        w.cases(&f, &pos(&a), |w, h| { let f = w.rule_mp(&g[1], &[h]); Ok(w.anything(&f, &pos(&a))) }, |w, h| Ok(w.recast("Pos", h, &a)))
    });
    // The square of a real number that is not 0 is above 0
    m.lemma("posSquare", "(all xa (=> (Real xa) (~ (= xa 0)) (Pos (* xa xa))))", |w, g| {
        let s = times(&a, &a);
        let f = w.lemma("nnSquare", &[&a], &[&g[0]]);
        let f = w.lemma("nnCases", &[&s], &[&f]);
        w.cases(&f, &pos(&s), |_, h| Ok(h.clone()), |w, h| { let f = w.lemma("cancel", &[&a, &a], &[&g[1], h]); Ok(w.clash(&f, &g[1], &pos(&s))) })
    });
    m.lemma("nnDivide", "(all xa (all xb (=> (Pos xa) (<= 0 (* xa xb)) (<= 0 xb))))", |w, g| {
        let i = inv(&a);
        let z = w.lemma("posNotZero", &[&a], &[&g[0]]);
        let e = w.lemma("inverse", &[&a], &[&z]);
        let f = w.lemma("posInv", &[&a], &[&g[0]]);
        let f = w.lemma("posNn", &[&i], &[&f]);
        let f = w.lemma("nnMul", &[&i, &times(&a, &b)], &[&f, &g[1]]);
        let f = w.recast("0<=", &f, &times(&times(&a, &i), &b));
        let f = w.rule_rw("ua", &nn(&times(&name("ua"), &b)), &e, &f);
        Ok(w.recast("0<=", &f, &b))
    });
}

fn naturals(m: &mut Maker) {
    let (x, k, p) = (name("na"), name("ka"), name("Pa"));
    let next = |t: &Term| plus(t, &n(1));
    let step = "(all ka (=> (Pa ka) (Pa (+ ka 1))))";
    m.lemma("natZero", "(Nat 0)", |w, _| {
        let f = w.suppose::<()>(&read("(Pa 0)"), |w, h| w.suppose(&read(step), |_, _| Ok(h.clone())))?;
        let f = w.rule_ge("Pa", &f);
        Ok(fold(w, "gc", "Nat", "", NAT, &[&n(0)], &f))
    });
    m.lemma("natNext", "(all na (=> (Nat na) (Nat (+ na 1))))", |w, g| {
        let u = unfold(w, "gc", "Nat", "", NAT, &[&x], &g[0]);
        let u = w.rule_sp(&u, &[&p]);
        let f = w.suppose::<()>(&read("(Pa 0)"), |w, h| w.suppose(&read(step), |w, s| { let f = w.rule_mp(&u, &[h, s]); let s = w.rule_sp(s, &[&x]); Ok(w.rule_mp(&s, &[&f])) }))?;
        let f = w.rule_ge("Pa", &f);
        Ok(fold(w, "gc", "Nat", "", NAT, &[&next(&x)], &f))
    });
    m.lemma("induct", "(all Pa (=> (Pa 0) (all ka (=> (Nat ka) (Pa ka) (Pa (+ ka 1)))) (all na (=> (Nat na) (Pa na)))))", |w, g| {
        // For the property "natural, and Pa"
        let q = |t: &Term| and(&nat(t), &p.apply(t));
        let u = unfold(w, "gc", "Nat", "", NAT, &[&x], &g[2]);
        let u = w.rule_sp(&u, &[&fun("ua", &q(&name("ua")))]);
        let z = w.lemma("natZero", &[], &[]);
        let z = w.both(&z, &g[0]);
        let s = w.suppose::<()>(&q(&k), |w, h| {
            let (a, b) = w.halves(h).unwrap();
            let f = w.rule_sp(&g[1], &[&k]);
            let f = w.rule_mp(&f, &[&a, &b]);
            let c = w.lemma("natNext", &[&k], &[&a]);
            Ok(w.both(&c, &f))
        })?;
        let s = w.rule_ge("ka", &s);
        let f = w.rule_mp(&u, &[&z, &s]);
        Ok(w.halves(&f).unwrap().1)
    });
    m.lemma("natAdd", "(all ma (all na (=> (Nat ma) (Nat na) (Nat (+ ma na)))))", |w, g| {
        let a = name("ma");
        let z = w.recast("Nat", &g[0], &plus(&a, &n(0)));
        induct(w, &fun("ua", &nat(&plus(&a, &name("ua")))), &x, &g[1], &z, |w, _, i| { let f = w.lemma("natNext", &[&plus(&a, &k)], &[i]); Ok(w.recast("Nat", &f, &plus(&a, &next(&k)))) })
    });
    m.lemma("natMul", "(all ma (all na (=> (Nat ma) (Nat na) (Nat (* ma na)))))", |w, g| {
        let a = name("ma");
        let z = w.lemma("natZero", &[], &[]);
        let z = w.recast("Nat", &z, &times(&a, &n(0)));
        induct(w, &fun("ua", &nat(&times(&a, &name("ua")))), &x, &g[1], &z, |w, _, i| { let f = w.lemma("natAdd", &[&times(&a, &k), &a], &[i, &g[0]]); Ok(w.recast("Nat", &f, &times(&a, &next(&k)))) })
    });
    m.lemma("natNn", "(all na (=> (Nat na) (<= 0 na)))", |w, g| {
        let z = w.lemma("nnZero", &[], &[]);
        induct(w, &fun("ua", &nn(&name("ua"))), &x, &g[0], &z, |w, _, i| {
            let o = w.rule_li(&1.into());
            let f = w.lemma("posNnAdd", &[&n(1), &k], &[&o, i]);
            let f = w.recast("Pos", &f, &next(&k));
            Ok(w.lemma("posNn", &[&next(&k)], &[&f]))
        })
    });
    m.lemma("natReal", "(all na (=> (Nat na) (Real na)))", |w, g| { let f = w.lemma("natNn", &[&x], &[&g[0]]); Ok(w.lemma("nnReal", &[&x], &[&f])) });
    m.lemma("natCases", "(all na (=> (Nat na) (| (= na 0) (some ua (& (Nat ua) (= na (+ ua 1)))))))", |w, g| {
        let q = |t: &Term| or(&zero(t), &some("ub", &and(&nat(&name("ub")), &eq(t, &next(&name("ub"))))));
        let z = w.rule_rf(&n(0));
        let t = q(&n(0));
        let z = w.left(&z, t.of::<2>("|").unwrap()[1]);
        let p = fun("ua", &q(&name("ua")));
        induct(w, &p, &x, &g[0], &z, |w, h, _| {
            let r = w.rule_rf(&next(&k));
            let f = w.both(h, &r);
            let f = w.there_is("ub", &and(&nat(&name("ub")), &eq(&next(&k), &next(&name("ub")))), &k, &f);
            Ok(w.right(&zero(&next(&k)), &f))
        })
    });
    m.lemma("powNext", "(all xa (all na (=> (Nat na) (= (^ xa (+ na 1)) (* xa (^ xa na))))))", |w, g| { let f = ax(w, "power_1"); let f = w.rule_sp(&f, &[&name("xa"), &x]); Ok(w.rule_mp(&f, &[&g[0]])) });
    // Zero, or one more than a natural number: one step of going through the remainders
    m.lemma("natStep", "(all Pa (=> (Pa 0) (all ka (=> (Nat ka) (Pa (+ ka 1)))) (all na (=> (Nat na) (Pa na)))))", |w, g| {
        let f = w.lemma("natCases", &[&x], &[&g[2]]);
        let goal = p.apply(&x);
        w.cases(&f, &goal, |w, h| { let e = w.turned(h); Ok(w.rule_rw("ua", &p.apply(&name("ua")), &e, &g[0])) }, |w, h| w.take(h, &goal, |w, h| {
            let (a, b) = w.halves(h).unwrap();
            let f = w.rule_sp(&g[1], &[&name("ua")]);
            let f = w.rule_mp(&f, &[&a]);
            let e = w.turned(&b);
            Ok(w.rule_rw("ub", &p.apply(&name("ub")), &e, &f))
        }))
    });
    m.lemma("natPow", "(all xa (all na (=> (Nat xa) (Nat na) (Nat (^ xa na)))))", |w, g| {
        let a = name("xa");
        let z = w.lemma("natZero", &[], &[]);
        let z = w.lemma("natNext", &[&n(0)], &[&z]);
        let z = w.recast("Nat", &z, &power(&a, &n(0)));
        induct(w, &fun("ua", &nat(&power(&a, &name("ua")))), &x, &g[1], &z, |w, h, i| { let f = w.lemma("natMul", &[&a, &power(&a, &k)], &[&g[0], i]); powered(w, "Nat", &a, &k, h, &f) })
    });
    fn powered(w: &mut Writer, word: &str, a: &Term, k: &Term, h: &Fact, f: &Fact) -> Done {
        let e = w.lemma("powNext", &[a, k], &[h]);
        let e = w.turned(&e);
        Ok(w.rule_rw("ua", &call(word, &[&name("ua")]), &e, f))
    }
    for (l, word, mul, one) in [("posPow", "Pos", "posMul", "posNn"), ("realPow", "Real", "realMul", "posReal")] {
        m.lemma(l, &format!("(all xa (all na (=> ({word} xa) (Nat na) ({word} (^ xa na)))))"), |w, g| {
            let a = name("xa");
            let z = w.rule_li(&1.into());
            let z = if word == "Pos" { z } else { w.lemma(one, &[&n(1)], &[&z]) };
            let z = w.recast(word, &z, &power(&a, &n(0)));
            induct(w, &fun("ua", &call(word, &[&power(&a, &name("ua"))])), &x, &g[1], &z, |w, h, i| { let f = w.lemma(mul, &[&a, &power(&a, &k)], &[&g[0], i]); powered(w, word, &a, &k, h, &f) })
        });
    }
    // b^n is at least 1 if b is
    m.lemma("powOne", "(all xa (all na (=> (<= 0 (- xa 1)) (Nat na) (<= 0 (- (^ xa na) 1)))))", |w, g| {
        let a = name("xa");
        let z = w.lemma("nnZero", &[], &[]);
        let z = w.recast("0<=", &z, &minus(&power(&a, &n(0)), &n(1)));
        induct(w, &fun("ua", &nn(&minus(&power(&a, &name("ua")), &n(1)))), &x, &g[1], &z, |w, h, i| {
            // a b - 1 = (a - 1)(b - 1) + (a - 1) + (b - 1)
            let (s, t) = (minus(&a, &n(1)), minus(&power(&a, &k), &n(1)));
            let f = w.lemma("nnMul", &[&s, &t], &[&g[0], i]);
            let f = w.lemma("nnAdd", &[&times(&s, &t), &s], &[&f, &g[0]]);
            let f = w.lemma("nnAdd", &[&plus(&times(&s, &t), &s), &t], &[&f, i]);
            let f = w.recast("0<=", &f, &minus(&times(&a, &power(&a, &k)), &n(1)));
            let e = w.lemma("powNext", &[&a, &k], &[h]);
            let e = w.turned(&e);
            Ok(w.rule_rw("ua", &nn(&minus(&name("ua"), &n(1))), &e, &f))
        })
    });
    // Natural numbers without a gap between 0 and 1
    m.lemma("natGap", "(all na (=> (Nat na) (Pos na) (<= 0 (- na 1))))", |w, g| {
        let f = w.lemma("natCases", &[&x], &[&g[0]]);
        let goal = nn(&minus(&x, &n(1)));
        w.cases(&f, &goal, |w, h| { let f = w.lemma("posNotZero", &[&x], &[&g[1]]); Ok(w.clash(h, &f, &goal)) }, |w, h| w.take(h, &goal, |w, h| {
            let (a, b) = w.halves(h).unwrap();
            let u = name("ua");
            let f = w.lemma("natNn", &[&u], &[&a]);
            let f = w.recast("0<=", &f, &minus(&next(&u), &n(1)));
            let e = w.turned(&b);
            Ok(w.rule_rw("ub", &nn(&minus(&name("ub"), &n(1))), &e, &f))
        }))
    });
    // n - m is natural if it is not below 0
    m.lemma("natSub", "(all na (all ma (=> (Nat na) (Nat ma) (<= 0 (- na ma)) (Nat (- na ma)))))", |w, g| {
        let a = name("ma");
        // By induction over ma: n - m is natural, or below 0
        let q = |t: &Term| or(&nat(&minus(&x, t)), &pos(&minus(t, &x)));
        let z = w.recast("Nat", &g[0], &minus(&x, &n(0)));
        let z = w.left(&z, &pos(&minus(&n(0), &x)));
        let f = induct(w, &fun("ua", &q(&name("ua"))), &a, &g[1], &z, |w, _, i| {
            let t = next(&k);
            let goal = q(&t);
            w.cases(i, &goal, |w, h| {
                let d = minus(&x, &k);
                let f = w.lemma("natCases", &[&d], &[h]);
                w.cases(&f, &goal, |w, h| {
                    let o = w.rule_li(&1.into());
                    let e = w.turned(h);
                    let f = w.recast("Pos", &o, &minus(&n(1), &n(0)));
                    let f = w.rule_rw("ua", &pos(&minus(&n(1), &name("ua"))), &e, &f);
                    let f = w.recast("Pos", &f, &minus(&t, &x));
                    Ok(w.right(&nat(&minus(&x, &t)), &f))
                }, |w, h| w.take(h, &goal, |w, h| {
                    let (a, b) = w.halves(h).unwrap();
                    let u = name("ua");
                    let f = w.recast("Nat", &a, &minus(&next(&u), &n(1)));
                    let e = w.turned(&b);
                    let f = w.rule_rw("ub", &nat(&minus(&name("ub"), &n(1))), &e, &f);
                    let f = w.recast("Nat", &f, &minus(&x, &t));
                    Ok(w.left(&f, &pos(&minus(&t, &x))))
                }))
            }, |w, h| {
                let o = w.rule_li(&1.into());
                let f = w.lemma("posAdd", &[&minus(&k, &x), &n(1)], &[h, &o]);
                let f = w.recast("Pos", &f, &minus(&t, &x));
                Ok(w.right(&nat(&minus(&x, &t)), &f))
            })
        })?;
        let goal = nat(&minus(&x, &a));
        w.cases(&f, &goal, |_, h| Ok(h.clone()), |w, h| { let f = w.recast("Pos", h, &neg(&minus(&x, &a))); let f = w.lemma("nnClash", &[&minus(&x, &a)], &[&g[2], &f]); Ok(w.anything(&f, &goal)) })
    });
}

fn wholes(m: &mut Maker) {
    let (x, y) = (name("na"), name("ma"));
    m.line("");
    m.line(&format!("def whole {WHOLE}"));
    m.lemma("natWhole", "(all na (=> (Nat na) (whole na)))", |w, g| { let f = w.left(&g[0], &nat(&neg(&x))); Ok(fold(w, "gc", "whole", "", WHOLE, &[&x], &f)) });
    m.lemma("minusWhole", "(all na (=> (Nat (- na)) (whole na)))", |w, g| { let f = w.right(&nat(&x), &g[0]); Ok(fold(w, "gc", "whole", "", WHOLE, &[&x], &f)) });
    m.lemma("wholeCases", "(all na (=> (whole na) (| (Nat na) (Nat (- na)))))", |w, g| Ok(unfold(w, "gc", "whole", "", WHOLE, &[&x], &g[0])));
    m.lemma("wholeNeg", "(all na (=> (whole na) (whole (- na))))", |w, g| {
        let f = w.lemma("wholeCases", &[&x], &[&g[0]]);
        w.cases(&f, &whole(&neg(&x)), |w, h| { let f = w.recast("Nat", h, &neg(&neg(&x))); Ok(w.lemma("minusWhole", &[&neg(&x)], &[&f])) }, |w, h| Ok(w.lemma("natWhole", &[&neg(&x)], &[h])))
    });
    m.lemma("wholeReal", "(all na (=> (whole na) (Real na)))", |w, g| {
        let f = w.lemma("wholeCases", &[&x], &[&g[0]]);
        w.cases(&f, &real(&x), |w, h| Ok(w.lemma("natReal", &[&x], &[h])), |w, h| { let f = w.lemma("natReal", &[&neg(&x)], &[h]); let f = w.lemma("realNeg", &[&neg(&x)], &[&f]); Ok(w.recast("Real", &f, &x)) })
    });
    m.lemma("natMinus", "(all na (all ma (=> (Nat na) (Nat ma) (whole (- na ma)))))", |w, g| {
        let d = minus(&x, &y);
        let (a, b) = (w.lemma("natReal", &[&x], &[&g[0]]), w.lemma("natReal", &[&y], &[&g[1]]));
        let b = w.lemma("realNeg", &[&y], &[&b]);
        let r = w.lemma("realAdd", &[&x, &neg(&y)], &[&a, &b]);
        let f = w.lemma("signs", &[&d], &[&r]);
        w.cases(&f, &whole(&d), |w, h| { let f = w.lemma("natSub", &[&x, &y], &[&g[0], &g[1], h]); Ok(w.lemma("natWhole", &[&d], &[&f])) }, |w, h| {
            let f = w.recast("Pos", h, &minus(&y, &x));
            let f = w.lemma("posNn", &[&minus(&y, &x)], &[&f]);
            let f = w.lemma("natSub", &[&y, &x], &[&g[1], &g[0], &f]);
            let f = w.recast("Nat", &f, &neg(&d));
            Ok(w.lemma("minusWhole", &[&d], &[&f]))
        })
    });
    m.lemma("wholeAdd", "(all na (all ma (=> (whole na) (whole ma) (whole (+ na ma)))))", |w, g| {
        let s = plus(&x, &y);
        let goal = whole(&s);
        let (f, h) = (w.lemma("wholeCases", &[&x], &[&g[0]]), w.lemma("wholeCases", &[&y], &[&g[1]]));
        w.cases(&f, &goal, |w, a| w.cases(&h, &goal, |w, b| { let f = w.lemma("natAdd", &[&x, &y], &[a, b]); Ok(w.lemma("natWhole", &[&s], &[&f])) }, |w, b| {
            let f = w.lemma("natMinus", &[&x, &neg(&y)], &[a, b]);
            Ok(w.recast("whole", &f, &s))
        }), |w, a| w.cases(&h, &goal, |w, b| { let f = w.lemma("natMinus", &[&y, &neg(&x)], &[b, a]); Ok(w.recast("whole", &f, &s)) }, |w, b| {
            let f = w.lemma("natAdd", &[&neg(&x), &neg(&y)], &[a, b]);
            let f = w.recast("Nat", &f, &neg(&s));
            Ok(w.lemma("minusWhole", &[&s], &[&f]))
        }))
    });
    m.lemma("wholeMul", "(all na (all ma (=> (whole na) (whole ma) (whole (* na ma)))))", |w, g| {
        let s = times(&x, &y);
        let goal = whole(&s);
        let (f, h) = (w.lemma("wholeCases", &[&x], &[&g[0]]), w.lemma("wholeCases", &[&y], &[&g[1]]));
        let mut one = |w: &mut Writer, a: &Fact, b: &Fact, same: bool| {
            let [p, q] = [a, b].map(|f| f.says.of::<1>("Nat").unwrap()[0].clone());
            let f = w.lemma("natMul", &[&p, &q], &[a, b]);
            let f = w.recast("Nat", &f, &if same { s.clone() } else { neg(&s) });
            Ok::<Fact, ()>(w.lemma(if same { "natWhole" } else { "minusWhole" }, &[&s], &[&f]))
        };
        let one = std::cell::RefCell::new(&mut one);
        w.cases(&f, &goal, |w, a| w.cases(&h, &goal, |w, b| (one.borrow_mut())(w, a, b, true), |w, b| (one.borrow_mut())(w, a, b, false)), |w, a| w.cases(&h, &goal, |w, b| (one.borrow_mut())(w, a, b, false), |w, b| (one.borrow_mut())(w, a, b, true)))
    });
    m.lemma("wholePow", "(all xa (all na (=> (whole xa) (Nat na) (whole (^ xa na)))))", |w, g| {
        let (a, k) = (name("xa"), name("ka"));
        let p = fun("ua", &whole(&power(&a, &name("ua"))));
        let z = w.lemma("natZero", &[], &[]);
        let z = w.lemma("natNext", &[&n(0)], &[&z]);
        let z = w.lemma("natWhole", &[&plus(&n(0), &n(1))], &[&z]);
        let z = w.recast("whole", &z, &power(&a, &n(0)));
        let s = w.suppose::<()>(&nat(&k), |w, h| w.suppose(&p.apply(&k), |w, i| {
            let f = w.lemma("wholeMul", &[&a, &power(&a, &k)], &[&g[0], i]);
            let e = w.lemma("powNext", &[&a, &k], &[h]);
            let e = w.turned(&e);
            Ok(w.rule_rw("ua", &whole(&name("ua")), &e, &f))
        }))?;
        let s = w.rule_ge("ka", &s);
        let f = w.lemma("induct", &[&p], &[&z, &s]);
        let f = w.rule_sp(&f, &[&x]);
        Ok(w.rule_mp(&f, &[&g[1]]))
    });
    // A whole number above 0 is natural, and at least 1
    m.lemma("wholeNat", "(all na (=> (whole na) (<= 0 na) (Nat na)))", |w, g| {
        let f = w.lemma("wholeCases", &[&x], &[&g[0]]);
        w.cases(&f, &nat(&x), |_, h| Ok(h.clone()), |w, h| {
            let f = w.lemma("natNn", &[&neg(&x)], &[h]);
            let e = w.lemma("nnBoth", &[&x], &[&g[1], &f]);
            let e = w.turned(&e);
            let z = w.lemma("natZero", &[], &[]);
            Ok(w.rule_rw("ua", &nat(&name("ua")), &e, &z))
        })
    });
    // m z = c with a whole number z and 0 < c < m is not possible
    m.lemma("wholeNone", "(all na (all xa (all xb (=> (whole na) (= (* xa na) xb) (Pos xb) (Pos (- xa xb)) False))))", |w, g| {
        let (a, c) = (name("xa"), name("xb"));
        let o = w.lemma("wholeReal", &[&x], &[&g[0]]);
        let f = w.lemma("signs", &[&x], &[&o]);
        let sum = w.lemma("posAdd", &[&c, &minus(&a, &c)], &[&g[2], &g[3]]);
        let sum = w.recast("Pos", &sum, &a);
        let fail = name("False");
        w.cases(&f, &fail, |w, h| {
            let f = w.lemma("wholeNat", &[&x], &[&g[0], h]);
            let e = w.lemma("nnCases", &[&x], &[h]);
            w.cases(&e, &fail, |w, h| {
                // n >= 1, so m n - m >= 0, but m n = c < m
                let f = w.lemma("natGap", &[&x], &[&f, h]);
                let s = w.lemma("posNn", &[&a], &[&sum]);
                let f = w.lemma("nnMul", &[&a, &minus(&x, &n(1))], &[&s, &f]);
                let f = w.recast("0<=", &f, &minus(&times(&a, &x), &a));
                let f = w.rule_rw("ua", &nn(&minus(&name("ua"), &a)), &g[1], &f);
                let k = w.recast("Pos", &g[3], &neg(&minus(&c, &a)));
                Ok(w.lemma("nnClash", &[&minus(&c, &a)], &[&f, &k]))
            }, |w, h| {
                let f = w.lemma("mulZero", &[&x, &a], &[h]);
                let r = w.rule_ri(&times(&x, &a), &times(&a, &x));
                let f = w.rule_rw("ua", &zero(&name("ua")), &r, &f);
                let f = w.rule_rw("ua", &zero(&name("ua")), &g[1], &f);
                let z = w.lemma("posNotZero", &[&c], &[&g[2]]);
                Ok(w.clash(&f, &z, &fail))
            })
        }, |w, h| {
            let f = w.lemma("posMul", &[&a, &neg(&x)], &[&sum, h]);
            let f = w.recast("Pos", &f, &neg(&times(&a, &x)));
            let f = w.rule_rw("ua", &pos(&neg(&name("ua"))), &g[1], &f);
            Ok(w.lemma("posClash", &[&c], &[&g[2], &f]))
        })
    });
    // Division with remainder: n = m q + r with 0 <= r < m
    let rest = |n: &Term, m: &Term| {
        let (q, r) = (name("ua"), name("ub"));
        some("ua", &some("ub", &and(&whole(&q), &and(&nat(&r), &and(&eq(n, &plus(&times(m, &q), &r)), &pos(&minus(m, &r)))))))
    };
    // Puts such a sentence together again
    fn made(w: &mut Writer, n: &Term, m: &Term, q: &Term, r: &Term, f: [&Fact; 4]) -> Fact {
        let (a, b) = (name("ua"), name("ub"));
        let inside = |q: &Term, r: &Term| and(&whole(q), &and(&nat(r), &and(&eq(n, &plus(&times(m, q), r)), &pos(&minus(m, r)))));
        let g = w.both(f[2], f[3]);
        let g = w.both(f[1], &g);
        let g = w.both(f[0], &g);
        let g = w.there_is("ub", &inside(q, &b), r, &g);
        w.there_is("ua", &some("ub", &inside(&a, &b)), q, &g)
    }
    fn apart(w: &mut Writer, h: &Fact) -> [Fact; 4] {
        let (a, h) = w.halves(h).unwrap();
        let (b, h) = w.halves(&h).unwrap();
        let (c, d) = w.halves(&h).unwrap();
        [a, b, c, d]
    }
    let natural_rest = format!("(all na (all ma (=> (Nat ma) (Pos ma) (Nat na) {})))", rest(&x, &y));
    m.lemma("natRest", &natural_rest, |w, g| {
        let k = name("ka");
        let p = fun("uc", &rest(&name("uc"), &y));
        let next = plus(&k, &n(1));
        let z = {
            let t = w.lemma("natZero", &[], &[]);
            let q = w.lemma("natWhole", &[&n(0)], &[&t]);
            let e = w.rule_ri(&n(0), &plus(&times(&y, &n(0)), &n(0)));
            let d = w.recast("Pos", &g[1], &minus(&y, &n(0)));
            made(w, &n(0), &y, &n(0), &n(0), [&q, &t, &e, &d])
        };
        let s = w.suppose::<()>(&nat(&k), |w, _| w.suppose(&p.apply(&k), |w, i| {
            let goal = p.apply(&next);
            w.take(i, &goal, |w, i| w.take(i, &goal, |w, h| {
                let (q, r) = (name("ua"), name("ub"));
                let [fq, fr, fe, fd] = apart(w, h);
                // r + 1 is below m, or m itself
                let r1 = plus(&r, &n(1));
                let gap = minus(&y, &r);
                let f = w.lemma("posNn", &[&gap], &[&fd]);
                let f = w.lemma("natSub", &[&y, &r], &[&g[0], &fr, &f]);
                let f = w.lemma("natGap", &[&gap], &[&f, &fd]);
                let f = w.lemma("nnCases", &[&minus(&gap, &n(1))], &[&f]);
                let e = w.rule_rf(&next);
                let e = w.rule_rw("uc", &eq(&next, &plus(&name("uc"), &n(1))), &fe, &e);
                w.cases(&f, &goal, |w, h| {
                    let d = w.recast("Pos", h, &minus(&y, &r1));
                    let b = w.lemma("natNext", &[&r], &[&fr]);
                    let c = w.rule_ri(&plus(&plus(&times(&y, &q), &r), &n(1)), &plus(&times(&y, &q), &r1));
                    let e = w.rule_rw("uc", &eq(&next, &name("uc")), &c, &e);
                    Ok(made(w, &next, &y, &q, &r1, [&fq, &b, &e, &d]))
                }, |w, h| {
                    let t = w.lemma("natZero", &[], &[]);
                    let o = w.lemma("natNext", &[&n(0)], &[&t]);
                    let o = w.lemma("natWhole", &[&plus(&n(0), &n(1))], &[&o]);
                    let o = w.recast("whole", &o, &n(1));
                    let q1 = plus(&q, &n(1));
                    let a = w.lemma("wholeAdd", &[&q, &n(1)], &[&fq, &o]);
                    let d = w.recast("Pos", &g[1], &minus(&y, &n(0)));
                    // m q + r + 1 = m (q + 1) - (m - r - 1)
                    let c = w.rule_ri(&plus(&plus(&times(&y, &q), &r), &n(1)), &minus(&times(&y, &q1), &minus(&gap, &n(1))));
                    let c = w.rule_rw("uc", &eq(&plus(&plus(&times(&y, &q), &r), &n(1)), &minus(&times(&y, &q1), &name("uc"))), h, &c);
                    let e = w.rule_rw("uc", &eq(&next, &name("uc")), &c, &e);
                    let c = w.rule_ri(&minus(&times(&y, &q1), &n(0)), &plus(&times(&y, &q1), &n(0)));
                    let e = w.rule_rw("uc", &eq(&next, &name("uc")), &c, &e);
                    Ok(made(w, &next, &y, &q1, &n(0), [&a, &t, &e, &d]))
                })
            }))
        }))?;
        let s = w.rule_ge("ka", &s);
        let f = w.lemma("induct", &[&p], &[&z, &s]);
        let f = w.rule_sp(&f, &[&x]);
        Ok(w.rule_mp(&f, &[&g[2]]))
    });
    // The step from p and q to m q - p ... : the smaller pair in the proof that no fraction has the square k
    m.lemma("noRoot", "(all kb (all mb (=> (Nat kb) (Nat mb) (Pos (- kb (* mb mb))) (Pos (- (* (+ mb 1) (+ mb 1)) kb)) (all na (=> (Nat na) (all ma (all ub (=> (Nat ma) (Nat ub) (<= 0 (- na ub)) (= (* ma ma) (* kb (* ub ub))) (= ub 0)))))))))", |w, g| {
        let (kb, mb, k, a, b) = (name("kb"), name("mb"), name("ka"), name("ma"), name("ub"));
        let body = |t: &Term| read("(all ma (all ub (=> (Nat ma) (Nat ub) (<= 0 (- uc ub)) (= (* ma ma) (* kb (* ub ub))) (= ub 0))))").put("uc", t);
        let p = fun("uc", &body(&name("uc")));
        let square = eq(&times(&a, &a), &times(&kb, &times(&b, &b)));
        let goal = zero(&b);
        let nat_q = |w: &mut Writer, h: &Fact| w.lemma("natNn", &[&b], &[h]);
        let z = w.suppose::<()>(&nat(&a), |w, _| w.suppose(&nat(&b), |w, fb| w.suppose(&nn(&minus(&n(0), &b)), |w, h| w.suppose(&square, |w, _| {
            let f = nat_q(w, fb);
            let h = w.recast("0<=", h, &neg(&b));
            Ok(w.lemma("nnBoth", &[&b], &[&f, &h]))
        }))))?;
        let z = w.rule_ge("ub", &z);
        let z = w.rule_ge("ma", &z);
        let s = w.suppose::<()>(&nat(&k), |w, _| w.suppose(&body(&k), |w, i| {
            let f = w.suppose::<()>(&nat(&a), |w, fa| w.suppose(&nat(&b), |w, fb| w.suppose(&nn(&minus(&plus(&k, &n(1)), &b)), |w, h| w.suppose(&square, |w, e| {
                let f = nat_q(w, fb);
                let f = w.lemma("nnCases", &[&b], &[&f]);
                w.cases(&f, &goal, |w, pb| {
                    // With d = p - m q and c = k q - m p: c^2 = k d^2 and 0 < d < q
                    let d = minus(&a, &times(&mb, &b));
                    let mq = w.lemma("natMul", &[&mb, &b], &[&g[1], fb]);
                    let known_real = |w: &mut Writer, t: &Term, f: &Fact| w.lemma("natReal", &[t], &[f]);
                    let (ra, rmq) = (known_real(w, &a, fa), known_real(w, &times(&mb, &b), &mq));
                    let nmq = w.lemma("realNeg", &[&times(&mb, &b)], &[&rmq]);
                    let rd = w.lemma("realAdd", &[&a, &neg(&times(&mb, &b))], &[&ra, &nmq]);
                    let sum = plus(&a, &times(&mb, &b));
                    let (na, nq) = (w.lemma("natNn", &[&a], &[fa]), w.lemma("natNn", &[&times(&mb, &b)], &[&mq]));
                    let ns = w.lemma("nnAdd", &[&a, &times(&mb, &b)], &[&na, &nq]);
                    // d (p + m q) = (k - m^2) q^2 is above 0
                    let bb = w.lemma("posMul", &[&b, &b], &[pb, pb]);
                    let low = minus(&kb, &times(&mb, &mb));
                    let f = w.lemma("posMul", &[&low, &times(&b, &b)], &[&g[2], &bb]);
                    let f = w.recast("Pos", &f, &minus(&times(&kb, &times(&b, &b)), &times(&times(&mb, &mb), &times(&b, &b))));
                    let back = w.turned(e);
                    let f = w.rule_rw("uc", &pos(&minus(&name("uc"), &times(&times(&mb, &mb), &times(&b, &b)))), &back, &f);
                    let above = w.recast("Pos", &f, &times(&d, &sum));
                    let sign = w.lemma("signs", &[&d], &[&rd]);
                    let fd = w.cases(&sign, &pos(&d), |w, h| {
                        let c = w.lemma("nnCases", &[&d], &[h]);
                        w.cases(&c, &pos(&d), |_, h| Ok(h.clone()), |w, h| {
                            let f = w.lemma("mulZero", &[&d, &sum], &[h]);
                            let g = w.lemma("posNotZero", &[&times(&d, &sum)], &[&above]);
                            Ok(w.clash(&f, &g, &pos(&d)))
                        })
                    }, |w, h| {
                        let f = w.lemma("posNn", &[&neg(&d)], &[h]);
                        let f = w.lemma("nnMul", &[&neg(&d), &sum], &[&f, &ns]);
                        let g = w.recast("Pos", &above, &neg(&times(&neg(&d), &sum)));
                        let f = w.lemma("nnClash", &[&times(&neg(&d), &sum)], &[&f, &g]);
                        Ok(w.anything(&f, &pos(&d)))
                    })?;
                    // (m + 1) q - p, times (m + 1) q + p, is ((m + 1)^2 - k) q^2 and above 0
                    let m1 = plus(&mb, &n(1));
                    let (t, up) = (minus(&times(&m1, &b), &a), plus(&times(&m1, &b), &a));
                    let high = minus(&times(&m1, &m1), &kb);
                    let f = w.lemma("posMul", &[&high, &times(&b, &b)], &[&g[3], &bb]);
                    let f = w.recast("Pos", &f, &minus(&times(&times(&m1, &m1), &times(&b, &b)), &times(&kb, &times(&b, &b))));
                    let f = w.rule_rw("uc", &pos(&minus(&times(&times(&m1, &m1), &times(&b, &b)), &name("uc"))), &back, &f);
                    let above2 = w.recast("Pos", &f, &times(&t, &up));
                    let m1q = {
                        let f = w.lemma("natNext", &[&mb], &[&g[1]]);
                        w.lemma("natMul", &[&m1, &b], &[&f, fb])
                    };
                    let nm1q = w.lemma("natNn", &[&times(&m1, &b)], &[&m1q]);
                    let nup = w.lemma("nnAdd", &[&times(&m1, &b), &a], &[&nm1q, &na]);
                    let rt = {
                        let f = w.lemma("natReal", &[&times(&m1, &b)], &[&m1q]);
                        let h = w.lemma("realNeg", &[&a], &[&ra]);
                        w.lemma("realAdd", &[&times(&m1, &b), &neg(&a)], &[&f, &h])
                    };
                    let sign = w.lemma("signs", &[&t], &[&rt]);
                    let ft = w.cases(&sign, &pos(&t), |w, h| {
                        let c = w.lemma("nnCases", &[&t], &[h]);
                        w.cases(&c, &pos(&t), |_, h| Ok(h.clone()), |w, h| {
                            let f = w.lemma("mulZero", &[&t, &up], &[h]);
                            let g = w.lemma("posNotZero", &[&times(&t, &up)], &[&above2]);
                            Ok(w.clash(&f, &g, &pos(&t)))
                        })
                    }, |w, h| {
                        let f = w.lemma("posNn", &[&neg(&t)], &[h]);
                        let f = w.lemma("nnMul", &[&neg(&t), &up], &[&f, &nup]);
                        let g = w.recast("Pos", &above2, &neg(&times(&neg(&t), &up)));
                        let f = w.lemma("nnClash", &[&times(&neg(&t), &up)], &[&f, &g]);
                        Ok(w.anything(&f, &pos(&t)))
                    })?;
                    // d and c are natural
                    let f = w.lemma("posNn", &[&d], &[&fd]);
                    let nd = w.lemma("natSub", &[&a, &times(&mb, &b)], &[fa, &mq, &f]);
                    let c = minus(&times(&kb, &b), &times(&mb, &a));
                    // c q = p^2 - m p q = p d is not below 0
                    let f = w.lemma("nnMul", &[&a, &d], &[&na, &f]);
                    let f = w.recast("0<=", &f, &minus(&times(&a, &a), &times(&times(&mb, &a), &b)));
                    let f = w.rule_rw("uc", &nn(&minus(&name("uc"), &times(&times(&mb, &a), &b))), e, &f);
                    let f = w.recast("0<=", &f, &times(&b, &c));
                    let f = w.lemma("nnDivide", &[&b, &c], &[pb, &f]);
                    let kq = w.lemma("natMul", &[&kb, &b], &[&g[0], fb]);
                    let mp = w.lemma("natMul", &[&mb, &a], &[&g[1], fa]);
                    let nc = w.lemma("natSub", &[&times(&kb, &b), &times(&mb, &a)], &[&kq, &mp, &f]);
                    // c^2 = k d^2
                    let cc = times(&c, &c);
                    let form = |u: &Term| plus(&times(&kb, &times(&d, &d)), &times(&minus(&kb, &times(&mb, &mb)), &minus(&times(&kb, &times(&b, &b)), u)));
                    let r = w.rule_ri(&cc, &form(&times(&a, &a)));
                    let r = w.rule_rw("uc", &eq(&cc, &form(&name("uc"))), e, &r);
                    let v = w.rule_ri(&form(&times(&kb, &times(&b, &b))), &times(&kb, &times(&d, &d)));
                    let sq = w.rule_rw("uc", &eq(&cc, &name("uc")), &v, &r);
                    // d <= q - 1 <= ka, so d = 0 by the step before: but d is above 0
                    let gap = minus(&b, &d);
                    let fg = w.recast("Pos", &ft, &gap);
                    let f = w.lemma("posNn", &[&gap], &[&fg]);
                    let f = w.lemma("natSub", &[&b, &d], &[fb, &nd, &f]);
                    let f = w.lemma("natGap", &[&gap], &[&f, &fg]);
                    let f = w.lemma("nnAdd", &[&minus(&gap, &n(1)), &minus(&plus(&k, &n(1)), &b)], &[&f, h]);
                    let f = w.recast("0<=", &f, &minus(&k, &d));
                    let i = w.rule_sp(i, &[&c, &d]);
                    let f = w.rule_mp(&i, &[&nc, &nd, &f, &sq]);
                    let nz = w.lemma("posNotZero", &[&d], &[&fd]);
                    Ok(w.clash(&f, &nz, &goal))
                }, |_, h| Ok(h.clone()))
            }))))?;
            let f = w.rule_ge("ub", &f);
            Ok(w.rule_ge("ma", &f))
        }))?;
        let s = w.rule_ge("ka", &s);
        let f = w.lemma("induct", &[&p], &[&z, &s]);
        let f = w.rule_sp(&f, &[&x]);
        // The lemma binds its two letters behind the supposition that na is natural
        Ok({ let f = w.rule_mp(&f, &[&g[4]]); let f = w.rule_sp(&f, &[&a, &b]); w.rule_mp(&f, &[&g[5], &g[6], &g[7], &g[8]]) })
    });
    let whole_rest = format!("(all na (all ma (=> (Nat ma) (Pos ma) (whole na) {})))", rest(&x, &y));
    m.lemma("wholeRest", &whole_rest, |w, g| {
        let goal = rest(&x, &y);
        let f = w.lemma("wholeCases", &[&x], &[&g[2]]);
        w.cases(&f, &goal, |w, h| Ok(w.lemma("natRest", &[&x, &y], &[&g[0], &g[1], h])), |w, h| {
            let f = w.lemma("natRest", &[&neg(&x), &y], &[&g[0], &g[1], h]);
            w.take(&f, &goal, |w, f| w.take(f, &goal, |w, h| {
                let (q, r) = (name("ua"), name("ub"));
                let [fq, fr, fe, fd] = apart(w, h);
                let nq = w.lemma("wholeNeg", &[&q], &[&fq]);
                // n = m (-q) - r
                let e = w.rule_ri(&x, &neg(&neg(&x)));
                let e = w.rule_rw("uc", &eq(&x, &neg(&name("uc"))), &fe, &e);
                let c = w.lemma("natCases", &[&r], &[&fr]);
                w.cases(&c, &goal, |w, h| {
                    let e = w.rule_rw("uc", &eq(&x, &neg(&plus(&times(&y, &q), &name("uc")))), h, &e);
                    let c = w.rule_ri(&neg(&plus(&times(&y, &q), &n(0))), &plus(&times(&y, &neg(&q)), &n(0)));
                    let e = w.rule_rw("uc", &eq(&x, &name("uc")), &c, &e);
                    let t = w.lemma("natZero", &[], &[]);
                    let d = w.recast("Pos", &g[1], &minus(&y, &n(0)));
                    Ok(made(w, &x, &y, &neg(&q), &n(0), [&nq, &t, &e, &d]))
                }, |w, h| {
                    // r is above 0: n = m (-q - 1) + (m - r)
                    let pr = w.take(h, &pos(&r), |w, h| {
                        let (a, b) = w.halves(h).unwrap();
                        let f = w.lemma("natNn", &[&q], &[&a]);
                        let o = w.rule_li(&1.into());
                        let f = w.lemma("posNnAdd", &[&n(1), &q], &[&o, &f]);
                        let f = w.recast("Pos", &f, &plus(&q, &n(1)));
                        let e = w.turned(&b);
                        Ok(w.rule_rw("uc", &pos(&name("uc")), &e, &f))
                    })?;
                    let q1 = plus(&neg(&q), &n(-1));
                    let t = w.lemma("natZero", &[], &[]);
                    let o = w.lemma("natNext", &[&n(0)], &[&t]);
                    let o = w.recast("Nat", &o, &neg(&n(-1)));
                    let o = w.lemma("minusWhole", &[&n(-1)], &[&o]);
                    let a = w.lemma("wholeAdd", &[&neg(&q), &n(-1)], &[&nq, &o]);
                    let r1 = minus(&y, &r);
                    let f = w.lemma("posNn", &[&r1], &[&fd]);
                    let b = w.lemma("natSub", &[&y, &r], &[&g[0], &fr, &f]);
                    let c = w.rule_ri(&neg(&plus(&times(&y, &q), &r)), &plus(&times(&y, &q1), &r1));
                    let e = w.rule_rw("uc", &eq(&x, &name("uc")), &c, &e);
                    let d = w.recast("Pos", &pr, &minus(&y, &r1));
                    Ok(made(w, &x, &y, &q1, &r1, [&a, &b, &e, &d]))
                })
            }))
        })
    });
}
fn gaps(m: &mut Maker) {
    let (x, y) = (name("na"), name("ma"));
    // Between two neighbouring whole numbers there is none
    m.lemma("wholeStrict", "(all na (=> (whole na) (Pos na) (<= 0 (- na 1))))", |w, g| {
        let f = w.lemma("posNn", &[&x], &[&g[1]]);
        let f = w.lemma("wholeNat", &[&x], &[&g[0], &f]);
        Ok(w.lemma("natGap", &[&x], &[&f, &g[1]]))
    });
    m.lemma("wholeSplit", "(all na (=> (whole na) (| (<= 0 (- na)) (<= 0 (- na 1)))))", |w, g| {
        let r = w.lemma("wholeReal", &[&x], &[&g[0]]);
        let f = w.lemma("signs", &[&x], &[&r]);
        let (low, high) = (nn(&neg(&x)), nn(&minus(&x, &n(1))));
        w.cases(&f, &or(&low, &high), |w, h| {
            let f = w.lemma("nnCases", &[&x], &[h]);
            w.cases(&f, &or(&low, &high), |w, h| { let f = w.lemma("wholeStrict", &[&x], &[&g[0], h]); Ok(w.right(&low, &f)) }, |w, h| {
                let f = by(w, &[h, &r], &low)?;
                Ok(w.left(&f, &high))
            })
        }, |w, h| { let f = w.lemma("posNn", &[&neg(&x)], &[h]); Ok(w.left(&f, &high)) })
    });
    // Induction that begins at m
    m.lemma("inductFrom", "(all Pa (all ma (=> (Nat ma) (Pa ma) (all ka (=> (Nat ka) (<= 0 (- ka ma)) (Pa ka) (Pa (+ ka 1)))) (all na (=> (Nat na) (<= 0 (- na ma)) (Pa na))))))", |w, g| {
        let (p, k) = (name("Pa"), name("ka"));
        let q = fun("uc", &p.apply(&plus(&y, &name("uc"))));
        let e = w.rule_ri(&y, &plus(&y, &n(0)));
        let z = w.rule_rw("uc", &p.apply(&name("uc")), &e, &g[1]);
        let s = w.suppose::<()>(&nat(&k), |w, h| w.suppose(&q.apply(&k), |w, i| {
            let t = plus(&y, &k);
            let a = w.lemma("natAdd", &[&y, &k], &[&g[0], h]);
            let b = w.lemma("natNn", &[&k], &[h]);
            let b = w.recast("0<=", &b, &minus(&t, &y));
            let f = w.rule_sp(&g[2], &[&t]);
            let f = w.rule_mp(&f, &[&a, &b, i]);
            let e = w.rule_ri(&plus(&t, &n(1)), &plus(&y, &plus(&k, &n(1))));
            Ok(w.rule_rw("uc", &p.apply(&name("uc")), &e, &f))
        }))?;
        let s = w.rule_ge("ka", &s);
        let f = w.lemma("induct", &[&q], &[&z, &s]);
        let d = minus(&x, &y);
        let nd = w.lemma("natSub", &[&x, &y], &[&g[3], &g[0], &g[4]]);
        let f = w.rule_sp(&f, &[&d]);
        let f = w.rule_mp(&f, &[&nd]);
        let e = w.rule_ri(&plus(&y, &d), &x);
        Ok(w.rule_rw("uc", &p.apply(&name("uc")), &e, &f))
    });
    m.lemma("squareSame", "(all xa (all xb (=> (<= 0 xa) (<= 0 xb) (= (* xa xa) (* xb xb)) (= xa xb))))", |w, g| {
        let (a, b) = (name("xa"), name("xb"));
        let (d, s) = (minus(&a, &b), plus(&a, &b));
        let e = by(w, &[&g[2]], &zero(&times(&d, &s)))?;
        let f = w.lemma("productZero", &[&d, &s], &[&e]);
        w.cases(&f, &eq(&a, &b), |w, h| Ok(w.lemma("zeroSub", &[&a, &b], &[h])), |w, h| {
            // a = -b, and neither is below 0
            let e = by(w, &[h], &eq(&b, &neg(&a)))?;
            let f = w.rule_rw("uc", &nn(&name("uc")), &e, &g[1]);
            let za = w.lemma("nnBoth", &[&a], &[&g[0], &f]);
            by(w, &[&za, h], &eq(&a, &b))
        })
    });
}
/// Primes, as far as Euclid's proof that there is always another one
fn primes(m: &mut Maker) {
    let (x, y) = (name("na"), name("ma"));
    m.line("");
    m.line(&format!("def prime {PRIME}"));
    let meaning = read(PRIME);
    m.lemma("primeUse", &format!("(all na (=> (prime na) {}))", meaning.apply(&x)), |w, g| Ok(unfold(w, "gc", "prime", "", PRIME, &[&x], &g[0])));
    m.lemma("primeMake", &format!("(all na (=> {} (prime na)))", meaning.apply(&x)), |w, g| Ok(fold(w, "gc", "prime", "", PRIME, &[&x], &g[0])));
    m.lemma("primeNat", "(all na (=> (prime na) (Nat na)))", |w, g| { let f = w.lemma("primeUse", &[&x], &[&g[0]]); Ok(w.halves(&f).unwrap().0) });
    m.lemma("primeAbove", "(all na (=> (prime na) (Pos (- na 1))))", |w, g| { let f = w.lemma("primeUse", &[&x], &[&g[0]]); let f = w.halves(&f).unwrap().1; Ok(w.halves(&f).unwrap().0) });
    // A prime is d, or not a multiple of d
    m.lemma("primeRest", "(all na (all ma (=> (prime na) (Nat ma) (Pos (- ma 1)) (| (= na ma) (~ (some ud (& (whole ud) (= na (* ma ud)))))))))", |w, g| {
        let u = name("ud");
        let inside = and(&whole(&u), &eq(&x, &times(&y, &u)));
        let multiple = some("ud", &inside);
        let (one, two) = (eq(&x, &y), not(&multiple));
        let goal = or(&one, &two);
        let f = w.lemma("eitherWay", &[&multiple], &[]);
        w.cases(&f, &goal, |w, h| w.take(h, &goal, |w, h| {
            let (wu, e) = w.halves(h).ok_or(())?;
            let f = w.lemma("primeUse", &[&x], &[&g[0]]);
            let (nx, f) = w.halves(&f).ok_or(())?;
            let (px, only) = w.halves(&f).ok_or(())?;
            // n and d are above 0, so u is, and u is natural
            let p1 = w.rule_li(&1.into());
            let pd = w.lemma("posAdd", &[&minus(&y, &n(1)), &n(1)], &[&g[2], &p1]);
            let pd = w.recast("Pos", &pd, &y);
            let pn = w.lemma("posAdd", &[&minus(&x, &n(1)), &n(1)], &[&px, &p1]);
            let pn = w.recast("Pos", &pn, &x);
            let pn = w.rule_rw("uc", &pos(&name("uc")), &e, &pn);
            let pu = w.lemma("posDivide", &[&y, &u], &[&pd, &pn]);
            let pu = w.lemma("posNn", &[&u], &[&pu]);
            let nu = w.lemma("wholeNat", &[&u], &[&wu, &pu]);
            let _ = nx;
            let f = w.rule_sp(&only, &[&y, &u]);
            let f = w.rule_mp(&f, &[&g[1], &nu, &e]);
            w.cases(&f, &goal, |w, h| {
                let z = by(w, &[h], &zero(&minus(&y, &n(1))))?;
                let q = w.lemma("posNotZero", &[&minus(&y, &n(1))], &[&g[2]]);
                Ok(w.clash(&z, &q, &goal))
            }, |w, h| { let f = by(w, &[h, &e], &one)?; Ok(w.left(&f, &two)) })
        }), |w, h| Ok(w.right(&one, h)))
    });
    // A number above 0 that all numbers from 1 to n divide
    let multiple = |m: &Term, a: &Term| some("ub", &and(&nat(&name("ub")), &eq(m, &times(a, &name("ub")))));
    let common = |t: &Term| { let (m, a) = (name("ma"), name("ka")); some("ma", &and(&nat(&m), &and(&pos(&m), &all("ka", &imp(&nat(&a), &imp(&pos(&a), &imp(&nn(&minus(t, &a)), &multiple(&m, &a)))))))) };
    m.lemma("commonMultiple", &format!("(all na (=> (Nat na) {}))", common(&x)), |w, g| {
        let (k, a, m) = (name("kb"), name("ka"), name("ma"));
        let p = fun("uc", &common(&name("uc")));
        let inside = |t: &Term, m: &Term| and(&nat(m), &and(&pos(m), &all("ka", &imp(&nat(&a), &imp(&pos(&a), &imp(&nn(&minus(t, &a)), &multiple(m, &a)))))));
        let z = {
            let f = w.suppose::<()>(&nat(&a), |w, _| w.suppose(&pos(&a), |w, h| w.suppose(&nn(&minus(&n(0), &a)), |w, i| {
                let f = w.recast("0<=", i, &neg(&a));
                let q = w.recast("Pos", h, &neg(&neg(&a)));
                let f = w.lemma("nnClash", &[&neg(&a)], &[&f, &q]);
                Ok(w.anything(&f, &multiple(&n(1), &a)))
            })))?;
            let f = w.rule_ge("ka", &f);
            let (o, p1) = (w.nat(&n(1), &mut |_, _| None).ok_or(())?, w.rule_li(&1.into()));
            let f = w.both(&p1, &f);
            let f = w.both(&o, &f);
            w.there_is("ma", &inside(&n(0), &m), &n(1), &f)
        };
        let next = plus(&k, &n(1));
        let s = w.suppose::<()>(&nat(&k), |w, nk| w.suppose(&p.apply(&k), |w, i| w.take(i, &p.apply(&next), |w, h| {
            let (nm, f) = w.halves(h).ok_or(())?;
            let (pm, all) = w.halves(&f).ok_or(())?;
            let more = times(&m, &next);
            let nn1 = w.lemma("natNext", &[&k], &[nk]);
            let nmore = w.lemma("natMul", &[&m, &next], &[&nm, &nn1]);
            let kk = w.lemma("natNn", &[&k], &[nk]);
            let p1 = w.rule_li(&1.into());
            let pn = w.lemma("posNnAdd", &[&n(1), &k], &[&p1, &kk]);
            let pn = w.recast("Pos", &pn, &next);
            let pmore = w.lemma("posMul", &[&m, &next], &[&pm, &pn]);
            let f = w.suppose::<()>(&nat(&a), |w, na| w.suppose(&pos(&a), |w, pa| w.suppose(&nn(&minus(&next, &a)), |w, i| {
                let goal = multiple(&more, &a);
                let d = minus(&next, &a);
                let here = |w: &mut Writer, u: &Term, nu: &Fact, e: &Fact| { let f = w.both(nu, e); w.there_is("ub", &and(&nat(&name("ub")), &eq(&more, &times(&a, &name("ub")))), u, &f) };
                let c = w.lemma("nnCases", &[&d], &[i]);
                w.cases(&c, &goal, |w, h| {
                    // a is below k + 1, so it is at most k and divides m
                    let nd = w.lemma("natSub", &[&next, &a], &[&nn1, na, i]);
                    let f = w.lemma("natGap", &[&d], &[&nd, h]);
                    let f = w.recast("0<=", &f, &minus(&k, &a));
                    let f = { let s = w.rule_sp(&all, &[&a]); w.rule_mp(&s, &[na, pa, &f]) };
                    w.take(&f, &goal, |w, h| {
                        let u = name("ub");
                        let (nu, e) = w.halves(h).ok_or(())?;
                        let t = times(&u, &next);
                        let nt = w.lemma("natMul", &[&u, &next], &[&nu, &nn1]);
                        let e = by(w, &[&e], &eq(&more, &times(&a, &t)))?;
                        Ok(here(w, &t, &nt, &e))
                    })
                }, |w, h| { let e = by(w, &[h], &eq(&more, &times(&a, &m)))?; Ok(here(w, &m, &nm, &e)) })
            })))?;
            let f = w.rule_ge("ka", &f);
            let f = w.both(&pmore, &f);
            let f = w.both(&nmore, &f);
            Ok(w.there_is("ma", &inside(&next, &m), &more, &f))
        })))?;
        let s = w.rule_ge("kb", &s);
        let f = w.lemma("induct", &[&p], &[&z, &s]);
        let f = w.rule_sp(&f, &[&x]);
        Ok(w.rule_mp(&f, &[&g[0]]))
    });
    // Every number above 1 is divided by a prime: the smallest one that is not would be no prime, so it would be a product of smaller ones
    let factor = |t: &Term| some("ma", &and(&call("prime", &[&name("ma")]), &multiple(t, &name("ma"))));
    m.lemma("primeFactor", &format!("(all na (=> (Nat na) (all mb (=> (Nat mb) (Pos (- mb 1)) (<= 0 (- na mb)) {}))))", factor(&name("mb"))), |w, g| {
        let (k, b, p1) = (name("kb"), name("mb"), w.rule_li(&1.into()));
        let body = |t: &Term| all("mb", &imp(&nat(&b), &imp(&pos(&minus(&b, &n(1))), &imp(&nn(&minus(t, &b)), &factor(&b)))));
        let p = fun("uc", &body(&name("uc")));
        // t = q u with a prime q
        let made = |w: &mut Writer, t: &Term, q: &Term, u: &Term, pq: &Fact, nu: &Fact, e: &Fact| {
            let f = w.both(nu, e);
            let f = w.there_is("ub", &and(&nat(&name("ub")), &eq(t, &times(q, &name("ub")))), u, &f);
            let f = w.both(pq, &f);
            w.there_is("ma", &and(&call("prime", &[&name("ma")]), &multiple(t, &name("ma"))), q, &f)
        };
        let z = w.suppose::<()>(&nat(&b), |w, _| w.suppose(&pos(&minus(&b, &n(1))), |w, h| w.suppose(&nn(&minus(&n(0), &b)), |w, i| {
            let f = w.lemma("posAdd", &[&minus(&b, &n(1)), &n(1)], &[h, &p1]);
            let f = w.recast("Pos", &f, &neg(&minus(&n(0), &b)));
            let f = w.lemma("nnClash", &[&minus(&n(0), &b)], &[i, &f]);
            Ok(w.anything(&f, &factor(&b)))
        })))?;
        let z = w.rule_ge("mb", &z);
        let next = plus(&k, &n(1));
        let s = w.suppose::<()>(&nat(&k), |w, _| w.suppose(&body(&k), |w, i| {
            let f = w.suppose::<()>(&nat(&b), |w, nb| w.suppose(&pos(&minus(&b, &n(1))), |w, hb| w.suppose(&nn(&minus(&next, &b)), |w, low| {
                let goal = factor(&b);
                let no = not(&goal);
                let f = w.suppose::<()>(&no, |w, no| {
                    let (c, d) = (name("ka"), name("na"));
                    let (o1, o2) = (eq(&c, &n(1)), eq(&d, &n(1)));
                    let f = w.suppose::<()>(&nat(&c), |w, nc| w.suppose(&nat(&d), |w, nd| w.suppose(&eq(&b, &times(&c, &d)), |w, e| {
                        let want = or(&o1, &o2);
                        // Either factor is 1, or above 1
                        let pb = w.lemma("posAdd", &[&minus(&b, &n(1)), &n(1)], &[hb, &p1]);
                        let pb = w.recast("Pos", &pb, &b);
                        let pcd = w.rule_rw("uc", &pos(&name("uc")), e, &pb);
                        let one = |w: &mut Writer, t: &Term, u: &Term, nt: &Fact, nu: &Fact, ptu: &Fact| -> Done {
                            let r = w.lemma("natNn", &[u], &[nu]);
                            let q = w.lemma("nnCases", &[u], &[&r]);
                            let goal = or(&zero(&minus(t, &n(1))), &pos(&minus(t, &n(1))));
                            w.cases(&q, &goal, |w, pu| {
                                let f = w.recast("Pos", ptu, &times(u, t));
                                let f = w.lemma("posDivide", &[u, t], &[pu, &f]);
                                let f = w.lemma("natGap", &[t], &[nt, &f]);
                                let f = w.lemma("nnCases", &[&minus(t, &n(1))], &[&f]);
                                w.cases(&f, &goal, |w, h| Ok(w.right(&zero(&minus(t, &n(1))), h)), |w, h| Ok(w.left(h, &pos(&minus(t, &n(1))))))
                            }, |w, h| {
                                let s = ptu.says.of::<1>("Pos").unwrap()[0].clone();
                                let f = by(w, &[h], &zero(&s))?;
                                let q = w.lemma("posNotZero", &[&s], &[ptu]);
                                Ok(w.clash(&f, &q, &goal))
                            })
                        };
                        let (fc, fd) = (one(w, &c, &d, nc, nd, &pcd)?, one(w, &d, &c, nd, nc, &pcd)?);
                        w.cases(&fc, &want, |w, h| { let f = w.lemma("zeroSub", &[&c, &n(1)], &[h]); Ok(w.left(&f, &o2)) }, |w, pc| {
                            w.cases(&fd, &want, |w, h| { let f = w.lemma("zeroSub", &[&d, &n(1)], &[h]); Ok(w.right(&o1, &f)) }, |w, pd| {
                                // c is smaller than c d = b, so a prime divides it, and b as well
                                let q = w.lemma("posAdd", &[&minus(&c, &n(1)), &n(1)], &[pc, &p1]);
                                let q = w.recast("Pos", &q, &c);
                                let f = w.lemma("posMul", &[&c, &minus(&d, &n(1))], &[&q, pd]);
                                let f = w.recast("Pos", &f, &minus(&times(&c, &d), &c));
                                let back = w.turned(e);
                                let f = w.rule_rw("uc", &pos(&minus(&name("uc"), &c)), &back, &f);
                                let l = w.lemma("posNn", &[&minus(&b, &c)], &[&f]);
                                let l = w.lemma("natSub", &[&b, &c], &[nb, nc, &l]);
                                let f = w.lemma("natGap", &[&minus(&b, &c)], &[&l, &f]);
                                let f = w.lemma("nnAdd", &[&minus(&minus(&b, &c), &n(1)), &minus(&next, &b)], &[&f, low]);
                                let f = w.recast("0<=", &f, &minus(&k, &c));
                                let f = { let s = w.rule_sp(i, &[&c]); w.rule_mp(&s, &[nc, pc, &f]) };
                                let f = w.take(&f, &goal, |w, h| {
                                    let (pq, h) = w.halves(h).ok_or(())?;
                                    w.take(&h, &goal, |w, h| {
                                        let (q, u) = (name("ma"), name("ub"));
                                        let (nu, eu) = w.halves(h).ok_or(())?;
                                        let t = times(&u, &d);
                                        let nt = w.lemma("natMul", &[&u, &d], &[&nu, nd]);
                                        let e = by(w, &[e, &eu], &eq(&b, &times(&q, &t)))?;
                                        Ok(made(w, &b, &q, &t, &pq, &nt, &e))
                                    })
                                })?;
                                Ok(w.clash(&f, no, &want))
                            })
                        })
                    })))?;
                    let f = w.rule_ge("na", &f);
                    let f = w.rule_ge("ka", &f);
                    let f = w.both(hb, &f);
                    let f = w.both(nb, &f);
                    let pq = w.lemma("primeMake", &[&b], &[&f]);
                    let o = w.nat(&n(1), &mut |_, _| None).ok_or(())?;
                    let e = w.rule_ri(&b, &times(&b, &n(1)));
                    let f = made(w, &b, &b, &n(1), &pq, &o, &e);
                    Ok(w.clash(&f, no, &name("False")))
                })?;
                Ok(w.lemma("contrary", &[&goal], &[&f]))
            })))?;
            Ok(w.rule_ge("mb", &f))
        }))?;
        let s = w.rule_ge("kb", &s);
        let f = w.lemma("induct", &[&p], &[&z, &s]);
        let f = w.rule_sp(&f, &[&x]);
        let f = w.rule_mp(&f, &[&g[0]]);
        let f = w.rule_sp(&f, &[&b]);
        Ok(w.rule_mp(&f, &[&g[1], &g[2], &g[3]]))
    });
    // Euclid: a prime that divides m + 1, where all numbers up to n divide m, is larger than n
    m.lemma("euclid", "(all na (=> (Nat na) (some ma (& (prime ma) (Pos (- ma na))))))", |w, g| {
        let goal = some("ma", &and(&call("prime", &[&name("ma")]), &pos(&minus(&name("ma"), &x))));
        let c = w.lemma("commonMultiple", &[&x], &[&g[0]]);
        let [f] = c.says.of("some").ok_or(())?;
        // Under another name: the prime is called m as well
        let (f, m, q, u) = (f.clone(), name("mb"), name("ma"), name("ub"));
        let inner = w.suppose::<()>(&f.apply(&m), |w, h| {
            let (nm, h) = w.halves(h).ok_or(())?;
            let (pm, all) = w.halves(&h).ok_or(())?;
            let t = plus(&m, &n(1));
            let nt = w.lemma("natNext", &[&m], &[&nm]);
            let pt = w.recast("Pos", &pm, &minus(&t, &n(1)));
            let z = w.lemma("nnZero", &[], &[]);
            let z = w.recast("0<=", &z, &minus(&t, &t));
            let f = w.lemma("primeFactor", &[&t], &[&nt]);
            let f = w.rule_sp(&f, &[&t]);
            let f = w.rule_mp(&f, &[&nt, &pt, &z]);
            w.take(&f, &goal, |w, h| {
                let (pq, h) = w.halves(h).ok_or(())?;
                let (nq, aq) = (w.lemma("primeNat", &[&q], &[&pq]), w.lemma("primeAbove", &[&q], &[&pq]));
                let d = minus(&x, &q);
                let (rx, rq) = (w.lemma("natReal", &[&x], &[&g[0]]), w.lemma("natReal", &[&q], &[&nq]));
                let rq = w.lemma("realNeg", &[&q], &[&rq]);
                let r = w.lemma("realAdd", &[&x, &neg(&q)], &[&rx, &rq]);
                let c = w.lemma("signs", &[&d], &[&r]);
                w.cases(&c, &goal, |w, low| {
                    // q <= n divides m, and m + 1, so it divides 1
                    let p1 = w.rule_li(&1.into());
                    let f = w.lemma("posAdd", &[&minus(&q, &n(1)), &n(1)], &[&aq, &p1]);
                    let f = w.recast("Pos", &f, &q);
                    let f = { let s = w.rule_sp(&all, &[&q]); w.rule_mp(&s, &[&nq, &f, low]) };
                    let v = name("ud");
                    let [e] = f.says.of("some").ok_or(())?;
                    let e = e.clone();
                    let one = w.suppose::<()>(&e.apply(&v), |w, hv| w.take(&h, &goal, |w, hu| {
                        let (nv, ev) = w.halves(hv).ok_or(())?;
                        let (nu, eu) = w.halves(hu).ok_or(())?;
                        let z = minus(&u, &v);
                        let wz = w.lemma("natMinus", &[&u, &v], &[&nu, &nv]);
                        let e = by(w, &[&eu, &ev], &eq(&times(&q, &z), &n(1)))?;
                        let f = w.lemma("wholeNone", &[&z, &q, &n(1)], &[&wz, &e, &p1, &aq]);
                        Ok(w.anything(&f, &goal))
                    }))?;
                    let one = w.rule_ge("ud", &one);
                    Ok(w.lemma("someUse", &[&e, &goal], &[&f, &one]))
                }, |w, h| {
                    let f = w.recast("Pos", h, &minus(&q, &x));
                    let f = w.both(&pq, &f);
                    Ok(w.there_is("ma", &and(&call("prime", &[&name("ma")]), &pos(&minus(&name("ma"), &x))), &q, &f))
                })
            })
        })?;
        let inner = w.rule_ge("mb", &inner);
        Ok(w.lemma("someUse", &[&f, &goal], &[&c, &inner]))
    });
}

// ---------- the primes with a certificate ----------
/// x = p u for a whole number u
fn div(p: &Term, x: &Term) -> Term { let u = name("ud"); some("ud", &and(&whole(&u), &eq(x, &times(p, &u)))) }
/// The same with a natural number u
fn multiple(p: &Term, x: &Term) -> Term { let u = name("ub"); some("ub", &and(&nat(&u), &eq(x, &times(p, &u)))) }
fn parts(w: &mut Writer, h: &Fact) -> Vec<Fact> { match w.halves(h) { Some((a, b)) => { let mut v = parts(w, &a); v.extend(parts(w, &b)); v } None => vec![h.clone()] } }
/// `goal` from `there is`, with this letter for the number that is there
fn open(w: &mut Writer, h: &Fact, x: &str, goal: &Term, then: impl FnOnce(&mut Writer, &[Fact]) -> Done) -> Done {
    let [f] = h.says.of("some").ok_or(())?;
    let f = f.clone();
    let c = w.suppose::<()>(&f.apply(&name(x)), |w, h| { let v = parts(w, h); then(w, &v) })?;
    let c = w.rule_ge(x, &c);
    Ok(w.lemma("someUse", &[&f, goal], &[h, &c]))
}
/// `goal`, which says that there is one: this t, by these facts
fn made(w: &mut Writer, goal: &Term, t: &Term, from: &[&Fact]) -> Done {
    let (x, b) = goal.binds("some").ok_or(())?;
    let f = by_parts(w, from, &b.put(&x, t))?;
    Ok(w.there_is(&x, &b, t, &f))
}
fn by_parts(w: &mut Writer, from: &[&Fact], goal: &Term) -> Done {
    if let Some(f) = from.iter().find(|f| f.says.same(goal)) { return Ok((*f).clone()) }
    if let Some([p, q]) = goal.of("&") { let (p, q) = (p.clone(), q.clone()); let (f, g) = (by_parts(w, from, &p)?, by_parts(w, from, &q)?); return Ok(w.both(&f, &g)) }
    by(w, from, goal)
}
/// (P s) for the letter P, written with t, which is the same number
fn moved(w: &mut Writer, p: &Term, h: &Fact, s: &Term, t: &Term) -> Fact { let e = w.rule_ri(s, t); w.rule_rw("uc", &p.apply(&name("uc")), &e, h) }
/// x is above 0, because x = u + 1
fn after(w: &mut Writer, u: &Term, nu: &Fact, e: &Fact) -> Fact {
    let one = w.rule_li(&1.into());
    let f = w.lemma("natNn", &[u], &[nu]);
    let f = w.lemma("posNnAdd", &[&number(1), u], &[&one, &f]);
    let f = w.recast("Pos", &f, &plus(u, &number(1)));
    let e = w.turned(e);
    w.rule_rw("uc", &pos(&name("uc")), &e, &f)
}
/// Proves a goal made of `all` and `=>` from the inside
fn inside(w: &mut Writer, goal: &Term, given: &mut Vec<Fact>, then: impl FnOnce(&mut Writer, &[Fact], &Term) -> Done) -> Done {
    if let Some((x, b)) = goal.binds("all") { let f = inside(w, &b, given, then)?; return Ok(w.rule_ge(&x, &f)) }
    if let Some([p, q]) = goal.of("=>") { let (p, q) = (p.clone(), q.clone()); return w.suppose(&p, |w, h| { given.push(h.clone()); inside(w, &q, given, then) }) }
    then(w, given, goal)
}

fn orders(m: &mut Maker) {
    let [n, m_, a, k, l, p, q] = ["na", "ma", "xa", "ka", "kb", "nb", "Pa"].map(name);
    let one = number(1);
    m.lemma("powAdd", "(all xa (all ma (all na (=> (Nat ma) (Nat na) (= (^ xa (+ ma na)) (* (^ xa ma) (^ xa na)))))))", |w, g| {
        let u = name("ua");
        let same = |t: &Term| eq(&power(&a, &plus(&m_, t)), &times(&power(&a, &m_), &power(&a, t)));
        let r = w.rule_ri(&power(&a, &m_), &times(&power(&a, &m_), &power(&a, &number(0))));
        let e = w.rule_ri(&m_, &plus(&m_, &number(0)));
        let z = w.rule_rw("ua", &eq(&power(&a, &u), &times(&power(&a, &m_), &power(&a, &number(0)))), &e, &r);
        induct(w, &fun("ua", &same(&u)), &n, &g[1], &z, |w, nk, i| {
            let t = plus(&m_, &k);
            let nt = w.lemma("natAdd", &[&m_, &k], &[&g[0], nk]);
            let (f, h) = (w.lemma("powNext", &[&a, &t], &[&nt]), w.lemma("powNext", &[&a, &k], &[nk]));
            let next = plus(&k, &number(1));
            let e = w.rule_ri(&plus(&t, &number(1)), &plus(&m_, &next));
            let f = w.rule_rw("ua", &eq(&power(&a, &u), &times(&a, &power(&a, &t))), &e, &f);
            by(w, &[&f, &h, i], &same(&next))
        })
    });
    // What holds for j and for i + j holds for i. Then it holds for the remainders, and for the multiples of one number only
    let closed = "(all ra (all rb (=> (Nat ra) (Nat rb) (Pa rb) (Pa (+ ra rb)) (Pa ra))))";
    m.lemma("subMany", &format!("(all Pa (=> {closed} (all mb (=> (Nat mb) (Pa mb) (all na (=> (Nat na) (all ra (=> (Nat ra) (Pa (+ ra (* mb na))) (Pa ra)))))))))"), |w, g| {
        let (r, b, u) = (name("ra"), name("mb"), name("ua"));
        let same = |t: &Term| all("ra", &imp(&nat(&r), &imp(&q.apply(&plus(&r, &times(&b, t))), &q.apply(&r))));
        let z = inside(w, &same(&number(0)), &mut vec![], |w, h, _| Ok(moved(w, &q, &h[1], &plus(&r, &times(&b, &number(0))), &r)))?;
        let f = induct(w, &fun("ua", &same(&u)), &n, &g[3], &z, |w, nk, i| {
            let next = plus(&k, &number(1));
            inside(w, &same(&next), &mut vec![], |w, h, _| {
                let t = plus(&r, &times(&b, &k));
                let nt = by(w, &[nk, &h[0], &g[1]], &nat(&t))?;
                let f = moved(w, &q, &h[1], &plus(&r, &times(&b, &next)), &plus(&t, &b));
                let c = w.rule_sp(&g[0], &[&t, &b]);
                let f = w.rule_mp(&c, &[&nt, &g[1], &g[2], &f]);
                let i = w.rule_sp(i, &[&r]);
                Ok(w.rule_mp(&i, &[&h[0], &f]))
            })
        })?;
        let f = w.rule_sp(&f, &[&r]);
        Ok(w.rule_mp(&f, &[&g[4], &g[5]]))
    });
    let least = "(some qa (& (Nat qa) (& (Pos qa) (& (Pa qa) (all xb (=> (Nat xb) (Pa xb) (some ub (& (Nat ub) (= xb (* qa ub))))))))))";
    m.lemma("least", &format!("(all Pa (=> {closed} (all na (=> (Nat na) (all ma (=> (Nat ma) (Pos ma) (<= 0 (- na ma)) (Pa ma) {least}))))))"), |w, g| {
        let u = name("ua");
        let there = read(least);
        let same = |t: &Term| all("ma", &imp(&nat(&m_), &imp(&pos(&m_), &imp(&nn(&minus(t, &m_)), &imp(&q.apply(&m_), &there)))));
        let z = inside(w, &same(&number(0)), &mut vec![], |w, h, goal| {
            let d = minus(&number(0), &m_);
            let f = w.recast("Pos", &h[1], &neg(&d));
            let f = w.lemma("nnClash", &[&d], &[&h[2], &f]);
            Ok(w.anything(&f, goal))
        })?;
        let f = induct(w, &fun("ua", &same(&u)), &n, &g[1], &z, |w, _, i| inside(w, &same(&plus(&k, &number(1))), &mut vec![], |w, h, goal| {
            let f = w.suppose::<()>(&not(goal), |w, none| {
                let (x, body) = goal.binds("some").ok_or(())?;
                let body = body.put(&x, &m_);
                let [_, r] = body.of("&").ok_or(())?;
                let [_, r] = r.of("&").ok_or(())?;
                let [_, all_] = r.of("&").ok_or(())?;
                let every = inside(w, &all_.clone(), &mut vec![], |w, v, goal| {
                    let (c, r, x) = (name("qc"), name("rb"), &name("xb"));
                    let f = w.lemma("natRest", &[x, &m_], &[&h[0], &h[1], &v[0]]);
                    open(w, &f, "qc", goal, |w, f| open(w, &f[0], "rb", goal, |w, f| {
                        let [wc, nr, e, small] = f else { return Err(()) };
                        // The quotient is not below 0
                        let rc = w.lemma("wholeReal", &[&c], &[wc]);
                        let low = w.suppose::<()>(&pos(&neg(&c)), |w, s| {
                            let wn = w.lemma("wholeNeg", &[&c], &[wc]);
                            let s = w.lemma("wholeStrict", &[&neg(&c)], &[&wn, s]);
                            let (pm, nx) = (w.lemma("posNn", &[&m_], &[&h[1]]), w.lemma("natNn", &[x], &[&v[0]]));
                            let s = w.lemma("nnMul", &[&m_, &minus(&neg(&c), &number(1))], &[&pm, &s]);
                            let s = w.lemma("nnAdd", &[&times(&m_, &minus(&neg(&c), &number(1))), x], &[&s, &nx]);
                            let t = neg(&minus(&m_, &r));
                            let e = by(w, &[e], &eq(&plus(&times(&m_, &minus(&neg(&c), &number(1))), x), &t))?;
                            let s = w.rule_rw("ua", &nn(&name("ua")), &e, &s);
                            let p = w.recast("Pos", small, &neg(&t));
                            Ok(w.lemma("nnClash", &[&t], &[&s, &p]))
                        })?;
                        let low = w.lemma("nnContrary", &[&c], &[&rc, &low]);
                        let nc = w.lemma("wholeNat", &[&c], &[wc, &low]);
                        let nnr = w.lemma("natNn", &[&r], &[nr]);
                        let f = w.lemma("nnCases", &[&r], &[&nnr]);
                        w.cases(&f, goal, |w, pr| {
                            let f = w.rule_rw("uc", &q.apply(&name("uc")), e, &v[1]);
                            let f = moved(w, &q, &f, &plus(&times(&m_, &c), &r), &plus(&r, &times(&m_, &c)));
                            let s = w.lemma("subMany", &[&q], &[&g[0]]);
                            let s = w.rule_sp(&s, &[&m_]);
                            let s = w.rule_mp(&s, &[&h[0], &h[3]]);
                            let s = w.rule_sp(&s, &[&c]);
                            let s = w.rule_mp(&s, &[&nc]);
                            let s = w.rule_sp(&s, &[&r]);
                            let f = w.rule_mp(&s, &[nr, &f]);
                            let wd = by(w, &[&h[0], nr], &whole(&minus(&m_, &r)))?;
                            let s = w.lemma("wholeStrict", &[&minus(&m_, &r)], &[&wd, small]);
                            let s = w.lemma("nnAdd", &[&minus(&minus(&m_, &r), &number(1)), &minus(&plus(&k, &number(1)), &m_)], &[&s, &h[2]]);
                            let s = w.recast("0<=", &s, &minus(&k, &r));
                            let i = w.rule_sp(i, &[&r]);
                            let f = w.rule_mp(&i, &[nr, pr, &s, &f]);
                            Ok(w.clash(&f, none, goal))
                        }, |w, z| made(w, goal, &c, &[&nc, z, e]))
                    }))
                })?;
                let f = made(w, goal, &m_, &[&h[0], &h[1], &h[3], &every])?;
                Ok(w.clash(&f, none, &name("False")))
            })?;
            Ok(w.lemma("contrary", &[goal], &[&f]))
        }))?;
        let f = w.rule_sp(&f, &[&m_]);
        Ok(w.rule_mp(&f, &[&g[2], &g[3], &g[4], &g[5]]))
    });
    // The lemma of Euclid
    m.lemma("primeSplit", &format!("(all na (all ma (all mb (=> (prime na) (Nat ma) (Nat mb) {} (| {} {})))))", multiple(&n, &times(&m_, &name("mb"))), multiple(&n, &m_), multiple(&n, &name("mb"))), |w, g| {
        let b = name("mb");
        let (one, two) = (multiple(&n, &m_), multiple(&n, &b));
        let goal = or(&one, &two);
        let f = fun("uc", &div(&n, &times(&name("uc"), &b)));
        let nn_ = w.lemma("primeNat", &[&n], &[&g[0]]);
        let above = w.lemma("primeAbove", &[&n], &[&g[0]]);
        let pn = { let p1 = w.rule_li(&1.into()); let f = w.lemma("posAdd", &[&minus(&n, &number(1)), &number(1)], &[&above, &p1]); w.recast("Pos", &f, &n) };
        let l = w.lemma("least", &[&f], &[]);
        let [c, _] = l.says.of("=>").ok_or(())?;
        let c = inside(w, &c.clone(), &mut vec![], |w, h, goal| open(w, &h[2], "qa", goal, |w, u| open(w, &h[3], "qb", goal, |w, v| made(w, goal, &minus(&name("qb"), &name("qa")), &[&u[0], &u[1], &v[0], &v[1]]))))?;
        let l = w.rule_mp(&l, &[&c]);
        let l = w.rule_sp(&l, &[&n]);
        let l = w.rule_mp(&l, &[&nn_]);
        let l = w.rule_sp(&l, &[&n]);
        let own = { let wb = w.lemma("natWhole", &[&b], &[&g[2]]); made(w, &f.apply(&n), &b, &[&wb])? };
        let z = { let z = w.lemma("nnZero", &[], &[]); w.recast("0<=", &z, &minus(&n, &n)) };
        let l = w.rule_mp(&l, &[&nn_, &pn, &z, &own]);
        let first = open(w, &g[3], "qa", &f.apply(&m_), |w, u| { let wu = w.lemma("natWhole", &[&name("qa")], &[&u[0]]); made(w, &f.apply(&m_), &name("qa"), &[&wu, &u[1]]) })?;
        let only = w.lemma("primeUse", &[&n], &[&g[0]]);
        let only = { let f = w.halves(&only).ok_or(())?.1; w.halves(&f).ok_or(())?.1 };
        open(w, &l, "ra", &goal, |w, d| {
            let r = name("ra");
            let [nr, _, own_r, every] = d else { return Err(()) };
            let f = w.rule_sp(every, &[&n]);
            let f = w.rule_mp(&f, &[&nn_, &own]);
            let h = w.rule_sp(every, &[&m_]);
            let h = w.rule_mp(&h, &[&g[1], &first]);
            open(w, &f, "qa", &goal, |w, f| open(w, &h, "qb", &goal, |w, h| {
                let o = w.rule_sp(&only, &[&r, &name("qa")]);
                let o = w.rule_mp(&o, &[nr, &f[0], &f[1]]);
                w.cases(&o, &goal, |w, e| {
                    let f = open(w, own_r, "qc", &two, |w, u| {
                        let c = name("qc");
                        let e = by(w, &[&u[1], e], &eq(&b, &times(&n, &c)))?;
                        let nb = w.lemma("natNn", &[&b], &[&g[2]]);
                        let nb = w.rule_rw("ua", &nn(&name("ua")), &e, &nb);
                        let s = w.lemma("nnDivide", &[&n, &c], &[&pn, &nb]);
                        let s = w.lemma("wholeNat", &[&c], &[&u[0], &s]);
                        made(w, &two, &c, &[&s, &e])
                    })?;
                    Ok(w.right(&one, &f))
                }, |w, e| { let f = made(w, &one, &name("qb"), &[&h[0], &h[1], &f[1], e])?; Ok(w.left(&f, &two)) })
            }))
        })
    });
    // A prime that divides a product of a prime and x is this prime, or divides x
    m.lemma("primeAmong", &format!("(all na (all nb (all mb (=> (prime na) (prime nb) (Nat mb) {} (| (= na nb) {})))))", multiple(&n, &times(&p, &name("mb"))), multiple(&n, &name("mb"))), |w, g| {
        let b = name("mb");
        let goal = or(&eq(&n, &p), &multiple(&n, &b));
        let nm = w.lemma("primeNat", &[&p], &[&g[1]]);
        let f = w.lemma("primeSplit", &[&n, &p, &b], &[&g[0], &nm, &g[2], &g[3]]);
        w.cases(&f, &goal, |w, h| open(w, h, "qa", &goal, |w, h| {
            let nn_ = w.lemma("primeNat", &[&n], &[&g[0]]);
            let only = w.lemma("primeUse", &[&p], &[&g[1]]);
            let only = { let f = w.halves(&only).ok_or(())?.1; w.halves(&f).ok_or(())?.1 };
            let f = w.rule_sp(&only, &[&n, &name("qa")]);
            let f = w.rule_mp(&f, &[&nn_, &h[0], &h[1]]);
            w.cases(&f, &goal, |w, e| {
                let above = w.lemma("primeAbove", &[&n], &[&g[0]]);
                let z = by(w, &[e], &zero(&minus(&n, &number(1))))?;
                let q = w.lemma("posNotZero", &[&minus(&n, &number(1))], &[&above]);
                Ok(w.clash(&z, &q, &goal))
            }, |w, e| { let f = by(w, &[&h[1], e], &eq(&n, &p))?; Ok(w.left(&f, &multiple(&n, &b))) })
        }), |w, h| Ok(w.right(&eq(&n, &p), h)))
    });
    let unit = |p: &Term, t: &Term| div(p, &minus(&power(&a, t), &number(1)));
    m.lemma("unitSub", &format!("(all xa (all nb (=> (Nat xa) (Nat nb) (all ra (all rb (=> (Nat ra) (Nat rb) {} {} {}))))))", unit(&p, &name("rb")), unit(&p, &plus(&name("ra"), &name("rb"))), unit(&p, &name("ra"))), |w, g| {
        let (r, s, u, v) = (name("ra"), name("rb"), name("qa"), name("qb"));
        let goal = unit(&p, &r);
        open(w, &g[4], "qa", &goal, |w, f| open(w, &g[5], "qb", &goal, |w, h| {
            let e = w.lemma("powAdd", &[&a, &r, &s], &[&g[2], &g[3]]);
            made(w, &goal, &minus(&v, &times(&power(&a, &r), &u)), &[&g[0], &g[2], &f[0], &f[1], &h[0], &h[1], &e])
        }))
    });
    m.lemma("unitMany", &format!("(all xa (all nb (all ma (=> (Nat xa) (Nat nb) (Nat ma) {} (all na (=> (Nat na) {}))))))", unit(&p, &m_), unit(&p, &times(&m_, &n))), |w, g| {
        let z = {
            let r = w.rule_ri(&minus(&power(&a, &number(0)), &number(1)), &times(&p, &number(0)));
            let e = w.rule_ri(&number(0), &times(&m_, &number(0)));
            let r = w.rule_rw("ua", &eq(&minus(&power(&a, &name("ua")), &number(1)), &times(&p, &number(0))), &e, &r);
            made(w, &unit(&p, &times(&m_, &number(0))), &number(0), &[&r])?
        };
        induct(w, &fun("ua", &unit(&p, &times(&m_, &name("ua")))), &n, &g[4], &z, |w, nk, i| {
            let (t, next) = (times(&m_, &k), times(&m_, &plus(&k, &number(1))));
            let goal = unit(&p, &next);
            open(w, i, "qa", &goal, |w, f| open(w, &g[3], "qb", &goal, |w, h| {
                let nt = w.lemma("natMul", &[&m_, &k], &[&g[2], nk]);
                let e = w.lemma("powAdd", &[&a, &t, &m_], &[&nt, &g[2]]);
                let s = w.rule_ri(&plus(&t, &m_), &next);
                let e = w.rule_rw("ua", &eq(&power(&a, &name("ua")), &times(&power(&a, &t), &power(&a, &m_))), &s, &e);
                made(w, &goal, &plus(&times(&power(&a, &t), &name("qb")), &name("qa")), &[&g[0], &nt, &f[0], &f[1], &h[0], &h[1], &e])
            }))
        })
    });
    // As many different things as numbers below n, each with a number below m: then n is at most m
    m.lemma("pigeons", "(all nb (=> (Nat nb) (all na (all gd (=> (Nat na) (all ra (=> (Nat ra) (Pos (- na ra)) (some ub (& (Nat ub) (& (Pos (- nb ub)) (gd ra ub)))))) (all ra (all rb (all ub (=> (Nat ra) (Nat rb) (Pos (- na ra)) (Pos (- na rb)) (gd ra ub) (gd rb ub) (= ra rb))))) (<= 0 (- nb na)))))))", |w, g| {
        let says = "(all na (all gd (=> (Nat na) (all ra (=> (Nat ra) (Pos (- na ra)) (some ub (& (Nat ub) (& (Pos (- nb ub)) (gd ra ub)))))) (all ra (all rb (all ub (=> (Nat ra) (Nat rb) (Pos (- na ra)) (Pos (- na rb)) (gd ra ub) (gd rb ub) (= ra rb))))) (<= 0 (- nb na)))))";
        let f = fun("nb", &read(says));
        let (r, s, u, c, gd) = (name("ra"), name("rb"), name("ub"), name("rc"), name("gd"));
        let z = inside(w, &f.apply(&number(0)), &mut vec![], |w, h, goal| {
            let c = w.lemma("natCases", &[&n], &[&h[0]]);
            w.cases(&c, goal, |w, e| { let z = w.lemma("nnZero", &[], &[]); let z = w.recast("0<=", &z, &minus(&number(0), &number(0))); let e = w.turned(e); Ok(w.rule_rw("ua", &nn(&minus(&number(0), &name("ua"))), &e, &z)) }, |w, e| open(w, e, "ua", goal, |w, e| {
                let nz = w.lemma("natZero", &[], &[]);
                let pn = after(w, &name("ua"), &e[0], &e[1]);
                let pn = w.recast("Pos", &pn, &minus(&n, &number(0)));
                let t = w.rule_sp(&h[1], &[&number(0)]);
                let t = w.rule_mp(&t, &[&nz, &pn]);
                open(w, &t, "ub", goal, |w, t| { let f = w.lemma("natNn", &[&u], &[&t[0]]); let q = w.recast("Pos", &t[1], &neg(&u)); let f = w.lemma("nnClash", &[&u], &[&f, &q]); Ok(w.anything(&f, goal)) })
            }))
        })?;
        let f = induct(w, &f, &p, &g[0], &z, |w, nk, i| inside(w, &f.apply(&plus(&k, &number(1))), &mut vec![], |w, h, goal| {
            let hit = some("rc", &and(&nat(&c), &and(&pos(&minus(&n, &c)), &gd.apply(&c).apply(&k))));
            // Below k + 1 and not k is below k
            fn below(w: &mut Writer, nk: &Fact, u: &Fact, small: &Fact, no: impl FnOnce(&mut Writer, &Fact) -> Done) -> Done {
                let (k, t) = (name("ka"), name("ub"));
                let goal = pos(&minus(&k, &t));
                let wh = by(w, &[nk, u], &whole(&minus(&plus(&k, &number(1)), &t)))?;
                let f = w.lemma("wholeStrict", &[&minus(&plus(&k, &number(1)), &t)], &[&wh, small]);
                let f = w.recast("0<=", &f, &minus(&k, &t));
                let f = w.lemma("nnCases", &[&minus(&k, &t)], &[&f]);
                w.cases(&f, &goal, |_, h| Ok(h.clone()), |w, h| { let e = by(w, &[h], &eq(&t, &k))?; let f = no(w, &e)?; Ok(w.anything(&f, &goal)) })
            }
            let e = w.lemma("eitherWay", &[&hit], &[]);
            w.cases(&e, goal, |w, hit| open(w, hit, "rc", goal, |w, at| {
                // Take the one with k away, and those above it move down by one
                let less = fun("ua", &fun("xd", &or(&and(&pos(&minus(&c, &name("ua"))), &gd.apply(&name("ua")).apply(&name("xd"))), &and(&nn(&minus(&name("ua"), &c)), &gd.apply(&plus(&name("ua"), &number(1))).apply(&name("xd"))))));
                let t = minus(&n, &number(1));
                let i = w.rule_sp(i, &[&t, &less]);
                let nt = {
                    let nc = w.lemma("natNn", &[&c], &[&at[0]]);
                    let p = w.lemma("posNnAdd", &[&minus(&n, &c), &c], &[&at[1], &nc]);
                    let p = w.recast("Pos", &p, &n);
                    let f = w.lemma("natGap", &[&n], &[&h[0], &p]);
                    let o = by(w, &[], &nat(&number(1)))?;
                    w.lemma("natSub", &[&n, &number(1)], &[&h[0], &o, &f])
                };
                let i = w.rule_mp(&i, &[&nt]);
                let [total, rest] = i.says.of("=>").ok_or(())?;
                let [same, _] = rest.of("=>").ok_or(())?;
                let (total, same) = (total.clone(), same.clone());
                let rc_ = w.lemma("natReal", &[&c], &[&at[0]]);
                let other = |w: &mut Writer, r: &Term, nr: &Fact, pr: &Fact, h1: &Fact, e: &Fact| { let f = w.rule_rw("uc", &gd.apply(r).apply(&name("uc")), e, h1); let s = w.rule_sp(&h[2], &[r, &c, &k]); w.rule_mp(&s, &[nr, &at[0], pr, &at[1], &f, &at[2]]) };
                let total = inside(w, &total, &mut vec![], |w, v, goal| {
                    let rr = w.lemma("natReal", &[&r], &[&v[0]]);
                    let d = minus(&r, &c);
                    let rd = by(w, &[&rr, &rc_], &real(&d))?;
                    let f = w.lemma("signs", &[&d], &[&rd]);
                    let p1 = w.rule_li(&1.into());
                    w.cases(&f, goal, |w, up| {
                        let q = plus(&r, &number(1));
                        let nq = w.lemma("natNext", &[&r], &[&v[0]]);
                        let pq = w.recast("Pos", &v[1], &minus(&n, &q));
                        let f = w.rule_sp(&h[1], &[&q]);
                        let f = w.rule_mp(&f, &[&nq, &pq]);
                        open(w, &f, "ub", goal, |w, f| {
                            let small = below(w, nk, &f[0], &f[1], |w, e| { let e = other(w, &q, &nq, &pq, &f[2], e); let s = by(w, &[&e], &eq(&minus(&r, &c), &number(-1)))?; let s = w.rule_rw("ua", &nn(&name("ua")), &s, up); let o = w.recast("Pos", &p1, &neg(&number(-1))); Ok(w.lemma("nnClash", &[&number(-1)], &[&s, &o])) })?;
                            let b = w.both(up, &f[2]);
                            let b = w.right(&and(&pos(&minus(&c, &r)), &gd.apply(&r).apply(&u)), &b);
                            made(w, goal, &u, &[&f[0], &small, &b])
                        })
                    }, |w, low| {
                        let low = w.recast("Pos", low, &minus(&c, &r));
                        let pr = w.lemma("posAdd", &[&minus(&t, &r), &number(1)], &[&v[1], &p1]);
                        let pr = w.recast("Pos", &pr, &minus(&n, &r));
                        let f = w.rule_sp(&h[1], &[&r]);
                        let f = w.rule_mp(&f, &[&v[0], &pr]);
                        open(w, &f, "ub", goal, |w, f| {
                            let small = below(w, nk, &f[0], &f[1], |w, e| { let e = other(w, &r, &v[0], &pr, &f[2], e); let z = by(w, &[&e], &zero(&minus(&c, &r)))?; let q = w.lemma("posNotZero", &[&minus(&c, &r)], &[&low]); Ok(w.clash(&z, &q, &name("False"))) })?;
                            let b = w.both(&low, &f[2]);
                            let b = w.left(&b, &and(&nn(&minus(&r, &c)), &gd.apply(&plus(&r, &number(1))).apply(&u)));
                            made(w, goal, &u, &[&f[0], &small, &b])
                        })
                    })
                })?;
                let same = inside(w, &same, &mut vec![], |w, v, goal| {
                    let p1 = w.rule_li(&1.into());
                    // Where they stood: the place, that it is natural and below n, and what is said of it
                    let place = |w: &mut Writer, x: &Term, nx: &Fact, px: &Fact, side: &Fact| {
                        let (s, has) = w.halves(side).ok_or(())?;
                        if s.says.of::<1>("Pos").is_some() { let f = w.lemma("posAdd", &[&minus(&t, x), &number(1)], &[px, &p1]); let f = w.recast("Pos", &f, &minus(&n, x)); return Ok((x.clone(), nx.clone(), f, s, has)) }
                        let y = plus(x, &number(1));
                        let ny = w.lemma("natNext", &[x], &[nx]);
                        let f = w.recast("Pos", px, &minus(&n, &y));
                        Ok::<_, ()>((y, ny, f, s, has))
                    };
                    let both = |w: &mut Writer, x: &Fact, y: &Fact| {
                        let (a1, a2, a3, a4, a5) = place(w, &r, &v[0], &v[2], x)?;
                        let (b1, b2, b3, b4, b5) = place(w, &s, &v[1], &v[3], y)?;
                        let f = w.rule_sp(&h[2], &[&a1, &b1, &u]);
                        let e = w.rule_mp(&f, &[&a2, &b2, &a3, &b3, &a5, &b5]);
                        let (up, down) = (a4.says.of::<1>("Pos").is_none(), b4.says.of::<1>("Pos").is_none());
                        if up == down { return by(w, &[&e], goal) }
                        let (low, high, d) = if up { (&b4, &a4, plus(&minus(&c, &s), &minus(&r, &c))) } else { (&a4, &b4, plus(&minus(&c, &r), &minus(&s, &c))) };
                        let [x] = low.says.of("Pos").ok_or(())?;
                        let [_, y] = high.says.of("<=").ok_or(())?;
                        let (x, y) = (x.clone(), y.clone());
                        let f = w.lemma("posNnAdd", &[&x, &y], &[low, high]);
                        let z = by(w, &[&e], &eq(&d, &number(-1)))?;
                        let f = w.rule_rw("ua", &pos(&name("ua")), &z, &f);
                        let q = w.recast("Pos", &p1, &neg(&number(-1)));
                        let f = w.lemma("posClash", &[&number(-1)], &[&f, &q]);
                        Ok(w.anything(&f, goal))
                    };
                    w.cases(&v[4], goal, |w, x| w.cases(&v[5], goal, |w, y| both(w, x, y), |w, y| both(w, x, y)), |w, x| w.cases(&v[5], goal, |w, y| both(w, x, y), |w, y| both(w, x, y)))
                })?;
                let f = w.rule_mp(&i, &[&total, &same]);
                Ok(w.recast("0<=", &f, &minus(&plus(&k, &number(1)), &n)))
            }), |w, none| {
                let i = w.rule_sp(i, &[&n, &gd]);
                let [_, rest] = i.says.of("=>").ok_or(())?;
                let [total, _] = rest.of("=>").ok_or(())?;
                let total = inside(w, &total.clone(), &mut vec![], |w, v, goal| {
                    let f = w.rule_sp(&h[1], &[&r]);
                    let f = w.rule_mp(&f, &[&v[0], &v[1]]);
                    open(w, &f, "ub", goal, |w, f| {
                        let small = below(w, nk, &f[0], &f[1], |w, e| { let g = w.rule_rw("uc", &gd.apply(&r).apply(&name("uc")), e, &f[2]); let g = made(w, &hit, &r, &[&v[0], &v[1], &g])?; Ok(w.clash(&g, none, &name("False"))) })?;
                        made(w, goal, &u, &[&f[0], &small, &f[2]])
                    })
                })?;
                let f = w.rule_mp(&i, &[&h[0], &total, &h[2]]);
                let o = by(w, &[], &nn(&number(1)))?;
                let f = w.lemma("nnAdd", &[&minus(&k, &n), &number(1)], &[&f, &o]);
                Ok(w.recast("0<=", &f, goal.split().1[1]))
            })
        }))?;
        let f = w.rule_sp(&f, &[&n, &gd]);
        Ok(w.rule_mp(&f, &[&g[1], &g[2], &g[3]]))
    });
    // a^m - 1 is a multiple of p, and a^t - 1 only for the multiples t of m. Then a^0, a^1, ..., a^(m-1) leave m different remainders, and none is 0
    let only = |p: &Term| all("kb", &imp(&nat(&l), &imp(&unit(p, &l), &multiple(&m_, &l))));
    m.lemma("orderSmall", &format!("(all xa (all nb (all ma (=> (Nat xa) (Nat nb) (Pos (- nb 1)) (Nat ma) (Pos ma) {} {} (<= 0 (- (- nb 1) ma))))))", unit(&p, &m_), only(&p)), |w, g| {
        let [na, np, above, nm, pm, own, only] = g else { return Err(()) };
        let (r, s, u) = (name("ra"), name("rb"), name("ub"));
        let t = minus(&p, &one);
        let p1 = w.rule_li(&1.into());
        let pp = { let f = w.lemma("posAdd", &[&t, &one], &[above, &p1]); w.recast("Pos", &f, &p) };
        let nt = { let f = w.lemma("natGap", &[&p], &[np, &pp]); let o = by(w, &[], &nat(&one))?; w.lemma("natSub", &[&p, &one], &[np, &o, &f]) };
        // a^i leaves the remainder y + 1
        let leaves = fun("ua", &fun("xd", &div(&p, &minus(&power(&a, &name("ua")), &plus(&name("xd"), &one)))));
        let f = w.lemma("pigeons", &[&t], &[&nt]);
        let f = w.rule_sp(&f, &[&m_, &leaves]);
        let f = w.rule_mp(&f, &[nm]);
        let [total, rest] = f.says.of("=>").ok_or(())?;
        let [same, _] = rest.of("=>").ok_or(())?;
        let (total, same) = (total.clone(), same.clone());
        // No multiple of p is 1
        let never = |w: &mut Writer, z: &Term, wz: &Fact, e: &Fact, goal: &Term| { let f = w.lemma("wholeNone", &[z, &p, &one], &[wz, e, &p1, above]); w.anything(&f, goal) };
        let wa = w.lemma("natWhole", &[&a], &[na]);
        let away = |w: &mut Writer, x: &Term, nx: &Fact, px: &Fact| { let f = w.lemma("posNn", &[&minus(&m_, x)], &[px]); let f = w.lemma("natSub", &[&m_, x], &[nm, nx, &f]); let e = w.lemma("powAdd", &[&a, x, &minus(&m_, x)], &[nx, &f]); let s = w.rule_ri(&plus(x, &minus(&m_, x)), &m_); (f, w.rule_rw("ua", &eq(&power(&a, &name("ua")), &times(&power(&a, x), &power(&a, &minus(&m_, x)))), &s, &e)) };
        let total = inside(w, &total, &mut vec![], |w, v, goal| {
            let x = power(&a, &r);
            let nx = w.lemma("natPow", &[&a, &r], &[na, &v[0]]);
            let f = w.lemma("natRest", &[&x, &p], &[np, &pp, &nx]);
            open(w, &f, "qa", goal, |w, f| open(w, &f[0], "rc", goal, |w, f| {
                let (q, c) = (name("qa"), name("rc"));
                let [wq, nc, e, small] = f else { return Err(()) };
                let z = w.lemma("natCases", &[&c], &[nc]);
                w.cases(&z, goal, |w, z| open(w, own, "qb", goal, |w, o| {
                    // Then a^m would be a multiple of p, and a^m - 1 too
                    let (nd, split) = away(w, &r, &v[0], &v[1]);
                    let y = minus(&times(&q, &power(&a, &minus(&m_, &r))), &name("qb"));
                    let wy = by(w, &[wq, &wa, &nd, &o[0]], &whole(&y))?;
                    let e = by(w, &[e, z, &split, &o[1]], &eq(&times(&p, &y), &one))?;
                    Ok(never(w, &y, &wy, &e, goal))
                }), |w, z| open(w, z, "ub", goal, |w, z| {
                    let s = w.rule_rw("ua", &pos(&minus(&p, &name("ua"))), &z[1], small);
                    let s = w.recast("Pos", &s, &minus(&t, &u));
                    let (_, b) = goal.binds("some").ok_or(())?;
                    let [_, b] = b.of("&").ok_or(())?;
                    let [_, b] = b.of("&").ok_or(())?;
                    let d = made(w, b, &q, &[wq, e, &z[1]])?;
                    made(w, goal, &u, &[&z[0], &s, &d])
                }))
            }))
        })?;
        // i <= j with the same remainder: a^(j - i) - 1 is a multiple of p, so m divides j - i, which is below m
        let near = |w: &mut Writer, x: &Term, y: &Term, nx: &Fact, ny: &Fact, px: &Fact, py: &Fact, hx: &Fact, hy: &Fact, low: &Fact| -> Done {
            let goal = eq(x, y);
            let d = minus(y, x);
            let nd = w.lemma("natSub", &[y, x], &[ny, nx, low]);
            let unit_d = unit(&p, &d);
            let f = open(w, hx, "qa", &unit_d, |w, i| open(w, hy, "qb", &unit_d, |w, j| open(w, own, "qc", &unit_d, |w, o| {
                let (nc, split) = away(w, x, nx, px);
                let e = w.lemma("powAdd", &[&a, x, &d], &[nx, &nd]);
                let s = w.rule_ri(&plus(x, &d), y);
                let e = w.rule_rw("ua", &eq(&power(&a, &name("ua")), &times(&power(&a, x), &power(&a, &d))), &s, &e);
                // a^d - 1 = a^(m-x) (a^y - a^x) - (a^m - 1)(a^d - 1)
                let c = power(&a, &minus(&m_, x));
                let quotient = minus(&times(&c, &minus(&name("qb"), &name("qa"))), &times(&name("qc"), &minus(&power(&a, &d), &one)));
                made(w, &unit_d, &quotient, &[&wa, &nd, &nc, &i[0], &i[1], &j[0], &j[1], &o[0], &o[1], &split, &e])
            })))?;
            let f = { let s = w.rule_sp(only, &[&d]); w.rule_mp(&s, &[&nd, &f]) };
            open(w, &f, "qa", &goal, |w, f| {
                let z = name("qa");
                let c = w.lemma("natCases", &[&z], &[&f[0]]);
                w.cases(&c, &goal, |w, e| by(w, &[e, &f[1]], &goal), |w, e| open(w, e, "ub", &goal, |w, e| {
                    // y - x = m (u + 1) >= m, and y < m
                    let nu = w.lemma("natNn", &[&u], &[&e[0]]);
                    let mm = w.lemma("posNn", &[&m_], &[pm]);
                    let g1 = w.lemma("nnMul", &[&m_, &u], &[&mm, &nu]);
                    let g2 = w.lemma("natNn", &[x], &[nx]);
                    let g3 = w.lemma("nnAdd", &[&times(&m_, &u), x], &[&g1, &g2]);
                    let e = by(w, &[&f[1], &e[1]], &eq(&plus(&times(&m_, &u), x), &neg(&minus(&m_, y))))?;
                    let g3 = w.rule_rw("ua", &nn(&name("ua")), &e, &g3);
                    let g4 = w.recast("Pos", py, &neg(&neg(&minus(&m_, y))));
                    let f = w.lemma("nnClash", &[&neg(&minus(&m_, y))], &[&g3, &g4]);
                    Ok(w.anything(&f, &goal))
                }))
            })
        };
        let same = inside(w, &same, &mut vec![], |w, v, goal| {
            let (rr, rs) = (w.lemma("natReal", &[&r], &[&v[0]]), w.lemma("natReal", &[&s], &[&v[1]]));
            let d = minus(&s, &r);
            let rd = by(w, &[&rr, &rs], &real(&d))?;
            let c = w.lemma("signs", &[&d], &[&rd]);
            w.cases(&c, goal, |w, h| near(w, &r, &s, &v[0], &v[1], &v[2], &v[3], &v[4], &v[5], h), |w, h| {
                let h = w.lemma("posNn", &[&neg(&d)], &[h]);
                let h = w.recast("0<=", &h, &minus(&r, &s));
                let e = near(w, &s, &r, &v[1], &v[0], &v[3], &v[2], &v[5], &v[4], &h)?;
                Ok(w.turned(&e))
            })
        })?;
        Ok(w.rule_mp(&f, &[&total, &same]))
    });
    // The certificate of Pratt: a^(n-1) - 1 is a multiple of n, and for each prime q that divides n - 1 the number a^((n-1)/q) - 1
    // has an inverse for n
    let has_inverse = "(all qa (all ka (=> (prime qa) (Nat ka) (= ma (* qa ka)) (some ua (& (whole ua) (some ub (& (whole ub) (= (* ua (- (^ xa ka) 1)) (+ 1 (* na ub))))))))))";
    m.lemma("pratt", &format!("(all na (all ma (all xa (=> (Nat na) (Nat ma) (Nat xa) (= na (+ ma 1)) (Pos ma) {} {has_inverse} (prime na)))))", unit(&n, &m_)), |w, g| {
        let [nn_, nm, na, e, pm, own, each] = g else { return Err(()) };
        let (x, y) = (name("nb"), name("mb"));
        let p1 = w.rule_li(&1.into());
        let above = { let r = w.rule_ri(&m_, &minus(&plus(&m_, &one), &one)); let f = w.rule_rw("ua", &pos(&name("ua")), &r, pm); let e = w.turned(e); w.rule_rw("ua", &pos(&minus(&name("ua"), &one)), &e, &f) };
        let pn = { let f = w.lemma("posAdd", &[&minus(&n, &one), &one], &[&above, &p1]); w.recast("Pos", &f, &n) };
        let meaning = read(PRIME).apply(&n);
        let [_, rest] = meaning.of("&").ok_or(())?;
        let [_, factors] = rest.of("&").ok_or(())?;
        // Their letters are taken
        let factors = all("nb", &all("mb", &factors.binds("all").ok_or(())?.1.binds("all").ok_or(())?.1.put("ma", &x)));
        let factors = inside(w, &factors, &mut vec![], |w, v, goal| {
            let [nx, ny, e1] = v else { return Err(()) };
            let c = w.lemma("natCases", &[&x], &[nx]);
            w.cases(&c, goal, |w, h| { let z = by(w, &[h, e1], &zero(&n))?; let q = w.lemma("posNotZero", &[&n], &[&pn]); Ok(w.clash(&z, &q, goal)) }, |w, h| open(w, h, "rc", goal, |w, h| {
                let u = name("rc");
                let c = w.lemma("natCases", &[&u], &[&h[0]]);
                w.cases(&c, goal, |w, z| { let e = by(w, &[z, &h[1]], &eq(&x, &one))?; Ok(w.left(&e, &eq(&y, &one))) }, |w, z| open(w, z, "xb", goal, |w, z| {
                    let px = { let f = w.lemma("natNn", &[&name("xb")], &[&z[0]]); let f = w.lemma("posNnAdd", &[&one, &name("xb")], &[&p1, &f]); let e = by(w, &[&z[1], &h[1]], &eq(&plus(&one, &name("xb")), &minus(&x, &one)))?; w.rule_rw("ua", &pos(&name("ua")), &e, &f) };
                    let mine = open(w, own, "qc", &unit(&x, &m_), |w, o| { let wy = w.lemma("natWhole", &[&y], &[ny]); made(w, &unit(&x, &m_), &times(&y, &name("qc")), &[&wy, &o[0], &o[1], e1]) })?;
                    // The least exponent r, and m = r s
                    let f = fun("uc", &unit(&x, &name("uc")));
                    let c = w.lemma("unitSub", &[&a, &x], &[na, nx]);
                    let least = w.lemma("least", &[&f], &[&c]);
                    let least = w.rule_sp(&least, &[&m_]);
                    let least = w.rule_mp(&least, &[nm]);
                    let least = w.rule_sp(&least, &[&m_]);
                    let z0 = { let z = w.lemma("nnZero", &[], &[]); w.recast("0<=", &z, &minus(&m_, &m_)) };
                    let least = w.rule_mp(&least, &[nm, pm, &z0, &mine]);
                    let full = open(w, &least, "ra", &only(&x), |w, d| {
                        let (r, s) = (name("ra"), name("rb"));
                        let [nr, _, own_r, every] = d else { return Err(()) };
                        let f = w.rule_sp(every, &[&m_]);
                        let f = w.rule_mp(&f, &[nm, &mine]);
                        open(w, &f, "rb", &only(&x), |w, f| {
                            let [ns, es] = f else { return Err(()) };
                            // s = 1, for otherwise a prime divides it
                            let single = eq(&s, &one);
                            let c = w.lemma("natCases", &[&s], &[ns]);
                            let is_one = w.cases(&c, &single, |w, h| { let z = by(w, &[h, es], &zero(&m_))?; let q = w.lemma("posNotZero", &[&m_], &[pm]); Ok(w.clash(&z, &q, &single)) }, |w, h| open(w, h, "ud", &single, |w, h| {
                                let c = w.lemma("natCases", &[&name("ud")], &[&h[0]]);
                                w.cases(&c, &single, |w, z| by(w, &[z, &h[1]], &single), |w, z| open(w, z, "xd", &single, |w, z| {
                                    let ps = { let f = w.lemma("natNn", &[&name("xd")], &[&z[0]]); let f = w.lemma("posNnAdd", &[&one, &name("xd")], &[&p1, &f]); let e = by(w, &[&z[1], &h[1]], &eq(&plus(&one, &name("xd")), &minus(&s, &one)))?; w.rule_rw("ua", &pos(&name("ua")), &e, &f) };
                                    let f = w.lemma("primeFactor", &[&s], &[ns]);
                                    let f = w.rule_sp(&f, &[&s]);
                                    let z0 = { let z = w.lemma("nnZero", &[], &[]); w.recast("0<=", &z, &minus(&s, &s)) };
                                    let f = w.rule_mp(&f, &[ns, &ps, &z0]);
                                    open(w, &f, "qa", &single, |w, f| open(w, &f[1], "qb", &single, |w, h| {
                                        let (q, t) = (name("qa"), times(&r, &name("qb")));
                                        let nt = w.lemma("natMul", &[&r, &name("qb")], &[nr, &h[0]]);
                                        let em = by(w, &[es, &h[1]], &eq(&m_, &times(&q, &t)))?;
                                        let i = w.rule_sp(each, &[&q, &t]);
                                        let i = w.rule_mp(&i, &[&f[0], &nt, &em]);
                                        let k = w.lemma("unitMany", &[&a, &x, &r], &[na, nx, nr, own_r]);
                                        let k = w.rule_sp(&k, &[&name("qb")]);
                                        let k = w.rule_mp(&k, &[&h[0]]);
                                        open(w, &i, "xc", &single, |w, i| open(w, &i[1], "ub", &single, |w, j| open(w, &k, "qc", &single, |w, k| {
                                            // x divides u (a^t - 1) and n, so 1
                                            let z = minus(&times(&name("xc"), &name("qc")), &times(&y, &name("ub")));
                                            let wy = w.lemma("natWhole", &[&y], &[ny]);
                                            let wz = by(w, &[&i[0], &j[0], &k[0], &wy], &whole(&z))?;
                                            let e = by(w, &[&j[1], &k[1], e1], &eq(&times(&x, &z), &one))?;
                                            let f = w.lemma("wholeNone", &[&z, &x, &one], &[&wz, &e, &p1, &px]);
                                            Ok(w.anything(&f, &single))
                                        })))
                                    }))
                                }))
                            }))?;
                            let em = by(w, &[es, &is_one], &eq(&r, &m_))?;
                            let f = inside(w, &all("kb", &imp(&nat(&l), &imp(&unit(&x, &l), &multiple(&r, &l)))), &mut vec![], |w, h, _| { let f = w.rule_sp(every, &[&l]); Ok(w.rule_mp(&f, &[&h[0], &h[1]])) })?;
                            Ok(w.rule_rw("uc", &all("kb", &imp(&nat(&l), &imp(&unit(&x, &l), &multiple(&name("uc"), &l)))), &em, &f))
                        })
                    })?;
                    let small = w.lemma("orderSmall", &[&a, &x, &m_], &[na, nx, &px, nm, pm, &mine, &full]);
                    // n - 1 <= x - 1 and n = x y: so y is 1
                    let c = w.lemma("natCases", &[&y], &[ny]);
                    w.cases(&c, goal, |w, h| { let z = by(w, &[h, e1], &zero(&n))?; let q = w.lemma("posNotZero", &[&n], &[&pn]); Ok(w.clash(&z, &q, goal)) }, |w, h| open(w, h, "ub", goal, |w, h| {
                        let v = name("ub");
                        let c = w.lemma("natCases", &[&v], &[&h[0]]);
                        w.cases(&c, goal, |w, z| { let e = by(w, &[z, &h[1]], &eq(&y, &one))?; Ok(w.right(&eq(&x, &one), &e)) }, |w, z| open(w, z, "sb", goal, |w, z| {
                            // x - n = - x (c + 1) < 0
                            let nc = w.lemma("natNn", &[&name("sb")], &[&z[0]]);
                            let nx_ = w.lemma("natNn", &[&x], &[nx]);
                            let f = w.lemma("nnMul", &[&x, &name("sb")], &[&nx_, &nc]);
                            let px_ = { let f = w.lemma("posAdd", &[&minus(&x, &one), &one], &[&px, &p1]); w.recast("Pos", &f, &x) };
                            let f = w.lemma("posNnAdd", &[&x, &times(&x, &name("sb"))], &[&px_, &f]);
                            let d = minus(&minus(&x, &one), &m_);
                            let e = by(w, &[e, e1, &h[1], &z[1]], &eq(&plus(&x, &times(&x, &name("sb"))), &neg(&d)))?;
                            let f = w.rule_rw("ua", &pos(&name("ua")), &e, &f);
                            let f = w.lemma("nnClash", &[&d], &[&small, &f]);
                            Ok(w.anything(&f, goal))
                        }))
                    }))
                }))
            }))
        })?;
        let f = w.both(&above, &factors);
        let f = w.both(nn_, &f);
        Ok(w.lemma("primeMake", &[&n], &[&f]))
    });
}

/// Powers and remainders with written numbers, for the certificates of large primes
fn powers(m: &mut Maker) {
    let [n, a] = ["na", "xa"].map(name);
    let one = number(1);
    // a^k leaves the remainder c, up to multiples of n
    let rest = |k: &Term, c: &Term| and(&nat(k), &and(&whole(c), &some("ud", &and(&whole(&name("ud")), &eq(&power(&a, k), &plus(c, &times(&n, &name("ud"))))))));
    // Sixteen digits more behind a number, in the base 16
    let digits = ["ka", "kb", "ma", "mb", "qa", "qb", "qc", "ra", "rb", "rc", "xb", "xc", "xd", "uc", "ud", "ub"].map(name);
    let long = digits.iter().fold(n.clone(), |s, d| plus(&times(&s, &number(16)), d));
    let says = [&n].into_iter().chain(&digits).rev().fold(imp(&eq(&a, &long), &nat(&a)), |s, d| imp(&nat(d), &s));
    let says = [&n].into_iter().chain(&digits).chain([&a]).rev().fold(says, |s, d| all(d.as_name().unwrap(), &s));
    m.lemma("natHex", &says.to_string(), |w, g| {
        let sixteen = by(w, &[], &nat(&number(16)))?;
        let (mut t, mut f) = (n.clone(), g[0].clone());
        for (d, h) in digits.iter().zip(&g[1..]) {
            let s = w.lemma("natMul", &[&t, &number(16)], &[&f, &sixteen]);
            f = w.lemma("natAdd", &[&times(&t, &number(16)), d], &[&s, h]);
            t = plus(&times(&t, &number(16)), d);
        }
        let e = w.turned(&g[17]);
        Ok(w.rule_rw("ua", &nat(&name("ua")), &e, &f))
    });
    m.lemma("modOne", &format!("(all na (all xa (=> (Nat xa) {})))", rest(&one, &a)), |w, g| {
        let wa = w.lemma("natWhole", &[&a], &[&g[0]]);
        let e = w.rule_ri(&power(&a, &one), &plus(&a, &times(&n, &number(0))));
        by_modulo(w, &rest(&one, &a), &number(0), &[&wa, &e])
    });
    let [k, l, c, d, e, q, s] = ["ka", "kb", "qa", "qb", "ra", "rb", "ma"].map(name);
    m.lemma("modMul", &format!("(all na (all xa (all ka (all kb (all qa (all qb (all ra (all rb (all ma (=> (Nat na) {} {} (Nat rb) (= (* qa qb) (+ ra (* na rb))) (= ma (+ ka kb)) {})))))))))) ", rest(&k, &c), rest(&l, &d), rest(&s, &e)).trim_end().to_string(), |w, g| {
        let goal = rest(&s, &e);
        let (x, y) = (parts(w, &g[1]), parts(w, &g[2]));
        open(w, &x[2], "xb", &goal, |w, u| open(w, &y[2], "xc", &goal, |w, v| {
            let p = w.lemma("powAdd", &[&a, &k, &l], &[&x[0], &y[0]]);
            let z = w.turned(&g[5]);
            let p = w.rule_rw("uc", &eq(&power(&a, &name("uc")), &times(&power(&a, &k), &power(&a, &l))), &z, &p);
            let ns = w.lemma("natAdd", &[&k, &l], &[&x[0], &y[0]]);
            let ns = w.rule_rw("uc", &nat(&name("uc")), &z, &ns);
            let r = by(w, &[&g[4]], &eq(&minus(&times(&c, &d), &times(&n, &q)), &e))?;
            let we = by(w, &[&g[0], &x[1], &y[1], &g[3]], &whole(&minus(&times(&c, &d), &times(&n, &q))))?;
            let we = w.rule_rw("uc", &whole(&name("uc")), &r, &we);
            let quotient = plus(&q, &plus(&times(&c, &name("xc")), &times(&name("xb"), &plus(&d, &times(&n, &name("xc"))))));
            let whole_ = by(w, &[&g[0], &g[3], &x[1], &y[1], &u[0], &v[0]], &whole(&quotient))?;
            let last = by(w, &[&p, &u[1], &v[1], &g[4]], &eq(&power(&a, &s), &plus(&e, &times(&n, &quotient))))?;
            by_modulo(w, &goal, &quotient, &[&ns, &we, &whole_, &last])
        }))
    });
    m.lemma("modEnd", &format!("(all na (all xa (all ma (=> {} {}))))", rest(&s, &one), div(&n, &minus(&power(&a, &s), &one))), |w, g| {
        let goal = div(&n, &minus(&power(&a, &s), &one));
        let x = parts(w, &g[0]);
        open(w, &x[2], "xb", &goal, |w, u| made(w, &goal, &name("xb"), &[&u[0], &u[1]]))
    });
    let has = "(some ua (& (whole ua) (some ub (& (whole ub) (= (* ua (- (^ xa ka) 1)) (+ 1 (* na ub)))))))";
    m.lemma("modUnit", &format!("(all na (all xa (all ka (all qa (all ra (all rb (=> {} (Nat ra) (Nat rb) (= (* ra (- qa 1)) (+ 1 (* na rb))) {has})))))))", rest(&k, &c)), |w, g| {
        let goal = read(has);
        let x = parts(w, &g[0]);
        open(w, &x[2], "xb", &goal, |w, u| {
            let (w1, w2) = (w.lemma("natWhole", &[&e], &[&g[1]]), w.lemma("natWhole", &[&q], &[&g[2]]));
            let (_, b) = goal.binds("some").ok_or(())?;
            let [_, b] = b.of("&").ok_or(())?;
            let f = made(w, &b.put("ua", &e), &plus(&q, &times(&e, &name("xb"))), &[&w1, &w2, &u[0], &u[1], &g[3]])?;
            made(w, &goal, &e, &[&w1, &f])
        })
    });
}
/// The parts of a remainder statement from its facts
fn by_modulo(w: &mut Writer, goal: &Term, quotient: &Term, from: &[&Fact]) -> Done {
    let [a, r] = goal.of("&").ok_or(())?;
    let [b, c] = r.of("&").ok_or(())?;
    let (a, b, c) = (a.clone(), b.clone(), c.clone());
    let (f, g, h) = (by_parts(w, from, &a)?, by_parts(w, from, &b)?, made(w, &c, quotient, from)?);
    let g = w.both(&g, &h);
    Ok(w.both(&f, &g))
}

/// The limit of a function as school defines it, with P for the numbers at which it is asked
fn limits(m: &mut Maker) {
    let [a, l, k, e, s, t, p, f, g_] = ["xa", "xb", "xc", "ea", "sa", "ta", "Pa", "Fa", "Fb"].map(name);
    let one = number(1);
    let near = |v: &Term, l: &Term, e: &Term| and(&pos(&minus(e, &minus(v, l))), &pos(&plus(e, &minus(v, l))));
    let within = |f: &Term, a: &Term, l: &Term, e: &Term, s: &Term| all("ta", &imp(&real(&t), &imp(&pos(&minus(s, &minus(&t, a))), &imp(&pos(&plus(s, &minus(&t, a))), &imp(&p.apply(&t), &near(&f.apply(&t), l, e))))));
    let limit = |f: &Term, a: &Term, l: &Term| all("ea", &imp(&pos(&e), &some("sa", &and(&pos(&s), &within(f, a, l, &e, &s)))));
    // The parts of a sum that is above 0: the first one is, the others are not below 0
    fn total(w: &mut Writer, v: &[Fact], goal: &Term) -> Fact {
        let of = |f: &Fact| f.says.split().1.last().map(|t| (*t).clone()).expect("a number");
        let strict = |f: &Fact| f.says.of::<1>("Pos").is_some();
        let (mut t, mut f) = (of(&v[0]), v[0].clone());
        for x in &v[1..] { let u = of(x); f = w.lemma(if strict(x) { "posAdd" } else { "posNnAdd" }, &[&t, &u], &[&f, x]); t = plus(&t, &u); }
        w.recast("Pos", &f, goal)
    }
    let times_ = |w: &mut Writer, x: &Fact, y: &Fact| { let [s, t] = [x, y].map(|f| f.says.of::<1>("Pos").expect("above 0")[0].clone()); w.lemma("posMul", &[&s, &t], &[x, y]) };
    m.lemma("smaller", "(all xa (all xb (=> (Pos xa) (Pos xb) (some xc (& (Pos xc) (& (<= 0 (- xa xc)) (<= 0 (- xb xc))))))))", |w, g| {
        let goal = read("(some xc (& (Pos xc) (& (<= 0 (- xa xc)) (<= 0 (- xb xc)))))");
        let d = minus(&a, &l);
        let (r1, r2) = (w.lemma("posReal", &[&a], &[&g[0]]), w.lemma("posReal", &[&l], &[&g[1]]));
        let r = by(w, &[&r1, &r2], &real(&d))?;
        let c = w.lemma("signs", &[&d], &[&r]);
        let z = w.lemma("nnZero", &[], &[]);
        w.cases(&c, &goal, |w, h| { let z = w.recast("0<=", &z, &minus(&l, &l)); made(w, &goal, &l, &[&g[1], h, &z]) }, |w, h| { let z = w.recast("0<=", &z, &minus(&a, &a)); let h = w.lemma("posNn", &[&neg(&d)], &[h]); let h = w.recast("0<=", &h, &minus(&l, &a)); made(w, &goal, &a, &[&g[0], &h, &z]) })
    });
    m.lemma("limConst", &format!("(all Pa (all xa (all xb {})))", limit(&fun("ua", &l), &a, &l)), |w, g| {
        let h = &g[0];
        let goal = some("sa", &and(&pos(&s), &within(&fun("ua", &l), &a, &l, &e, &s)));
        let p1 = w.rule_li(&1.into());
        let every = inside(w, &within(&fun("ua", &l), &a, &l, &e, &one), &mut vec![], |w, _, goal| { let [x, y] = goal.of("&").ok_or(())?; let [x, y] = [x, y].map(|x| x.of::<1>("Pos").expect("above 0")[0].clone()); let (x, y) = (w.recast("Pos", h, &x), w.recast("Pos", h, &y)); Ok(w.both(&x, &y)) })?;
        made(w, &goal, &one, &[&p1, &every])
    });
    m.lemma("limSelf", &format!("(all Pa (all xa {}))", limit(&fun("ua", &name("ua")), &a, &a)), |w, g| {
        let goal = some("sa", &and(&pos(&s), &within(&fun("ua", &name("ua")), &a, &a, &e, &s)));
        let every = inside(w, &within(&fun("ua", &name("ua")), &a, &a, &e, &e), &mut vec![], |w, h, _| Ok(w.both(&h[1], &h[2])))?;
        made(w, &goal, &e, &[&g[0], &every])
    });
    // The place s for e in the limit of a function
    fn place(w: &mut Writer, f: &Fact, e: &Term, pe: &Fact) -> Fact { let f = w.rule_sp(f, &[e]); w.rule_mp(&f, &[pe]) }
    // What the limit says at t, when s is at most the place there
    fn there(w: &mut Writer, every: &Fact, small: &Fact, h: &[Fact]) -> Vec<Fact> {
        let t = name("ta");
        let f = w.rule_sp(every, &[&t]);
        let [_, r] = f.says.of("=>").expect("an `if`");
        let [x, r] = r.of("=>").expect("an `if`");
        let [y, _] = r.of("=>").expect("an `if`");
        let (x, y) = (x.clone(), y.clone());
        let mut move_ = |k: usize, goal: &Term| { let [s] = h[k].says.of("Pos").expect("above 0"); let [_, d] = small.says.of("<=").expect("an order"); let (s, d) = (s.clone(), d.clone()); let f = w.lemma("posNnAdd", &[&s, &d], &[&h[k], small]); let [g] = goal.of("Pos").expect("above 0"); w.recast("Pos", &f, g) };
        let (x, y) = (move_(1, &x), move_(2, &y));
        let f = w.rule_mp(&f, &[&h[0], &x, &y, &h[3]]);
        parts(w, &f)
    }
    type Then<'t> = &'t dyn Fn(&mut Writer, &[Fact], &Term) -> Done;
    // Two limits, each with the same distance d, give one with the distance e
    let two = |w: &mut Writer, f1: &Fact, f2: &Fact, d: &Term, pd: &Fact, goal: &Term, then: Then| {
        let (x, y) = (place(w, f1, d, pd), place(w, f2, d, pd));
        open(w, &x, "sb", goal, |w, x| open(w, &y, "xd", goal, |w, y| {
            let c = w.lemma("smaller", &[&name("sb"), &name("xd")], &[&x[0], &y[0]]);
            open(w, &c, "uc", goal, |w, c| {
                let (_, b) = goal.binds("some").ok_or(())?;
                let [_, every] = b.of("&").ok_or(())?;
                let every = inside(w, &every.put("sa", &name("uc")), &mut vec![], |w, h, goal| {
                    let mut v = there(w, &x[1], &c[1], h);
                    v.extend(there(w, &y[1], &c[2], h));
                    then(w, &v, goal)
                })?;
                made(w, goal, &name("uc"), &[&c[0], &every])
            })
        }))
    };
    let sides = |goal: &Term| -> Option<[Term; 2]> { let [x, y] = goal.of("&")?; let ([x], [y]) = (x.of("Pos")?, y.of("Pos")?); Some([x.clone(), y.clone()]) };
    let head = |v: &str| format!("(all Pa (all Fa (all Fb (all xa (all xb (all xc {v}))))))");
    let sum = fun("ua", &plus(&f.apply(&name("ua")), &g_.apply(&name("ua"))));
    m.lemma("limAdd", &head(&imp(&limit(&f, &a, &l), &imp(&limit(&g_, &a, &k), &limit(&sum, &a, &plus(&l, &k)))).to_string()), |w, g| {
        let goal = some("sa", &and(&pos(&s), &within(&sum, &a, &plus(&l, &k), &e, &s)));
        let half = w.rule_li(&quod_num::Rat::frac(1, 2));
        let pd = w.lemma("posMul", &[&number(quod_num::Rat::frac(1, 2)), &e], &[&half, &g[2]]);
        let d = times(&number(quod_num::Rat::frac(1, 2)), &e);
        two(w, &g[0], &g[1], &d, &pd, &goal, &|w, v, goal| { let [x, y] = sides(goal).ok_or(())?; let (x, y) = (total(w, &[v[0].clone(), v[2].clone()], &x), total(w, &[v[1].clone(), v[3].clone()], &y)); Ok(w.both(&x, &y)) })
    });
    let product = fun("ua", &times(&f.apply(&name("ua")), &g_.apply(&name("ua"))));
    m.lemma("limMul", &head(&imp(&real(&l), &imp(&real(&k), &imp(&limit(&f, &a, &l), &imp(&limit(&g_, &a, &k), &limit(&product, &a, &times(&l, &k)))))).to_string()), |w, g| {
        let goal = some("sa", &and(&pos(&s), &within(&product, &a, &times(&l, &k), &e, &s)));
        // The distance d = e / (e + 1 + j + i), where j is above k and -k, and i above l and -l
        let above = |x: &Term| plus(&times(x, x), &one);
        let (i, j) = (above(&l), above(&k));
        let mut both = |x: &Term, r: &Fact| -> Result<[Fact; 2], ()> { Ok([by(w, &[r], &pos(&minus(&above(x), x)))?, by(w, &[r], &pos(&plus(&above(x), x)))?]) };
        let ([im, ip], [jm, jp]) = (both(&l, &g[0])?, both(&k, &g[1])?);
        let (pi, pj) = (by(w, &[&g[0]], &pos(&i))?, by(w, &[&g[1]], &pos(&j))?);
        let p1 = w.rule_li(&1.into());
        let rest = plus(&plus(&one, &i), &j);
        let pr = total(w, &[p1, pi, pj], &rest);
        let n = plus(&e, &rest);
        let pn = w.lemma("posAdd", &[&e, &rest], &[&g[4], &pr]);
        let v = inv(&n);
        let pv = w.lemma("posInv", &[&n], &[&pn]);
        let zn = w.lemma("posNotZero", &[&n], &[&pn]);
        let is = w.lemma("inverse", &[&n], &[&zn]);
        let d = times(&e, &v);
        let pd = w.lemma("posMul", &[&e, &v], &[&g[4], &pv]);
        // 1 - d and e - d (1 + i + j)
        let less = |w: &mut Writer, f: Fact, to: &Term| -> Done { let [t] = f.says.of("Pos").ok_or(())?; let e = by(w, &[&is], &eq(t, to))?; Ok(w.rule_rw("ua", &pos(&name("ua")), &e, &f)) };
        let e1 = { let f = w.lemma("posMul", &[&rest, &v], &[&pr, &pv]); less(w, f, &minus(&one, &d))? };
        let e0 = { let f = w.lemma("posMul", &[&d, &e], &[&pd, &g[4]]); less(w, f, &minus(&e, &times(&d, &rest)))? };
        let half = w.rule_li(&quod_num::Rat::frac(1, 2));
        two(w, &g[2], &g[3], &d, &pd, &goal, &|w, v, goal| {
            let [x, y] = sides(goal).ok_or(())?;
            let rim = times_(w, &pd, &e1);
            let mut one_side = |with: [[&Fact; 2]; 6], to: &Term| {
                let mut all = vec![e0.clone(), rim.clone()];
                for [x, y] in with { let f = times_(w, x, y); all.push(times_(w, &half, &f)); }
                total(w, &all, to)
            };
            let (am, ap, bm, bp) = (&v[0], &v[1], &v[2], &v[3]);
            let f = one_side([[am, &jp], [ap, &jm], [bm, &ip], [bp, &im], [am, bp], [ap, bm]], &x);
            let h = one_side([[am, &jm], [ap, &jp], [bm, &im], [bp, &ip], [am, bm], [ap, bp]], &y);
            Ok(w.both(&f, &h))
        })
    });
    let over = fun("ua", &inv(&f.apply(&name("ua"))));
    m.lemma("limInv", &format!("(all Pa (all Fa (all xa (all xb {}))))", imp(&real(&l), &imp(&not(&zero(&l)), &imp(&limit(&f, &a, &l), &limit(&over, &a, &inv(&l)))))), |w, g| {
        let goal = some("sa", &and(&pos(&s), &within(&over, &a, &inv(&l), &e, &s)));
        let q = times(&l, &l);
        let pq = w.lemma("posSquare", &[&l], &[&g[0], &g[1]]);
        let i = plus(&q, &one);
        let (im, ip, pi) = (by(w, &[&g[0]], &pos(&minus(&i, &l)))?, by(w, &[&g[0]], &pos(&plus(&i, &l)))?, by(w, &[&g[0]], &pos(&i))?);
        let (p1, half) = (w.rule_li(&1.into()), w.rule_li(&quod_num::Rat::frac(1, 2)));
        // d = e q / (2 (i e + 1))
        let ie = times_(w, &pi, &g[3]);
        let n = plus(&times(&i, &e), &one);
        let pn = w.lemma("posAdd", &[&times(&i, &e), &one], &[&ie, &p1]);
        let pv = w.lemma("posInv", &[&n], &[&pn]);
        let zn = w.lemma("posNotZero", &[&n], &[&pn]);
        let is = w.lemma("inverse", &[&n], &[&zn]);
        let hq = times_(w, &half, &pq);
        let ehq = times_(w, &g[3], &hq);
        let pd = times_(w, &ehq, &pv);
        let d = pd.says.of::<1>("Pos").ok_or(())?[0].clone();
        let h2 = number(quod_num::Rat::frac(1, 2));
        let less = |w: &mut Writer, f: Fact, to: &Term| -> Done { let [t] = f.says.of("Pos").ok_or(())?; let e = by(w, &[&is], &eq(t, to))?; Ok(w.rule_rw("ua", &pos(&name("ua")), &e, &f)) };
        // q/2 - d i, and e q/2 - d
        let g1 = { let f = times_(w, &hq, &pv); less(w, f, &minus(&times(&h2, &q), &times(&d, &i)))? };
        let g2 = { let f = times_(w, &pd, &ie); less(w, f, &minus(&times(&e, &times(&h2, &q)), &d))? };
        let near_ = place(w, &g[2], &d, &pd);
        open(w, &near_, "sb", &goal, |w, x| {
            let every = inside(w, &within(&over, &a, &inv(&l), &e, &name("sb")), &mut vec![], |w, h, goal| {
                let z = { let z = w.lemma("nnZero", &[], &[]); w.recast("0<=", &z, &minus(&name("sb"), &name("sb"))) };
                let v = there(w, &x[1], &z, h);
                let y = f.apply(&t);
                // y l is above q/2, so y is not 0
                let (o1, o2) = (times_(w, &v[0], &im), times_(w, &v[1], &ip));
                let (o1, o2) = (times_(w, &half, &o1), times_(w, &half, &o2));
                let more = total(w, &[g1.clone(), o1, o2], &minus(&times(&y, &l), &times(&h2, &q)));
                let py = total(w, &[more.clone(), hq.clone()], &times(&y, &l));
                let zy = w.deny::<()>(&zero(&y), |w, h| { let f = w.lemma("mulZero", &[&y, &l], &[h]); let q = w.lemma("posNotZero", &[&times(&y, &l)], &[&py]); Ok(w.clash(&f, &q, &name("False"))) })?;
                let zyl = w.lemma("posNotZero", &[&times(&y, &l)], &[&py]);
                let (i1, i2, i3) = (w.lemma("inverse", &[&y], &[&zy]), w.lemma("inverse", &[&l], &[&g[1]]), w.lemma("inverse", &[&times(&y, &l)], &[&zyl]));
                let pyl = w.lemma("posInv", &[&times(&y, &l)], &[&py]);
                let big = times_(w, &g[3], &more);
                let [x1, x2] = sides(goal).ok_or(())?;
                let mut side = |k: usize, to: &Term| -> Done {
                    let u = minus(&y, &l);
                    let f = total(w, &[big.clone(), g2.clone(), v[k].clone()], &if k == 1 { plus(&times(&e, &times(&y, &l)), &u) } else { minus(&times(&e, &times(&y, &l)), &u) });
                    let f = times_(w, &f, &pyl);
                    let [s] = f.says.of("Pos").ok_or(())?;
                    // 1/y - 1/l = -(y - l)/(y l)
                    let r = by(w, &[&i1, &i2, &i3], &eq(s, to))?;
                    Ok(w.rule_rw("uc", &pos(&name("uc")), &r, &f))
                };
                let (f, h) = (side(1, &x1)?, side(0, &x2)?);
                Ok(w.both(&f, &h))
            })?;
            made(w, &goal, &name("sb"), &[&x[0], &every])
        })
    });
    // Only the values at the numbers of P matter
    m.lemma("limSame", &format!("(all Pa (all Fa (all Fb (all xa (all xb (=> (all ta (=> (Real ta) (Pa ta) (= (Fa ta) (Fb ta)))) {} {}))))))", limit(&f, &a, &l), limit(&g_, &a, &l)), |w, g| {
        let goal = some("sa", &and(&pos(&s), &within(&g_, &a, &l, &e, &s)));
        let x = place(w, &g[1], &e, &g[2]);
        open(w, &x, "sb", &goal, |w, x| {
            let every = inside(w, &within(&g_, &a, &l, &e, &name("sb")), &mut vec![], |w, h, _| {
                let y = w.rule_sp(&x[1], &[&t]);
                let y = w.rule_mp(&y, &[&h[0], &h[1], &h[2], &h[3]]);
                let r = w.rule_sp(&g[0], &[&t]);
                let r = w.rule_mp(&r, &[&h[0], &h[3]]);
                Ok(w.rule_rw("uc", &near(&name("uc"), &l, &e), &r, &y))
            })?;
            made(w, &goal, &name("sb"), &[&x[0], &every])
        })
    });
}

/// Every fraction can be reduced: if p^2 = k q^2 leads to a contradiction where r does not divide both, it does so always
fn fractions(m: &mut Maker) {
    let [r, k, p, q, n, u, v] = ["ra", "qc", "ma", "mb", "ka", "xc", "xd"].map(name);
    let two = number(2);
    let root = |p: &Term, q: &Term| eq(&power(p, &two), &times(&k, &power(q, &two)));
    let given = |more: &[Term], p: &Term, q: &Term| [nat(p), nat(q), not(&zero(q)), root(p, q)].into_iter().chain(more.iter().cloned()).rev().fold(name("False"), |s, g| imp(&g, &s));
    let every = |more: &[Term]| all("ma", &all("mb", &given(more, &p, &q)));
    let reduced = or(&not(&div(&r, &p)), &not(&div(&r, &q)));
    let small = |n: &Term| nn(&minus(n, &q));
    m.lemma("reducedRoot", &format!("(all qc (all ra (=> (Nat ra) (Pos (- ra 1)) {} {})))", every(&[reduced]), every(&[])), |w, g| {
        // For all q up to n, by going from n to n + 1
        let form = every(&[small(&name("uc"))]);
        let zero_ = inside(w, &form.put("uc", &number(0)), &mut vec![], |w, h, _| {
            let f = w.lemma("natNn", &[&q], &[&h[1]]);
            let g = w.recast("0<=", &h[4], &neg(&q));
            let z = w.lemma("nnBoth", &[&q], &[&f, &g]);
            Ok(w.clash(&z, &h[2], &name("False")))
        })?;
        let f = induct(w, &fun("uc", &form), &q, &g[4], &zero_, |w, _, i| inside(w, &form.put("uc", &plus(&n, &number(1))), &mut vec![], |w, h, _| {
            let no = name("False");
            let first = |w: &mut Writer, or_: Fact| { let f = w.rule_sp(&g[2], &[&p, &q]); Ok::<_, ()>(w.rule_mp(&f, &[&h[0], &h[1], &h[2], &h[3], &or_])) };
            let c = w.lemma("eitherWay", &[&div(&r, &p)], &[]);
            w.cases(&c, &no, |w, dp| {
                let c = w.lemma("eitherWay", &[&div(&r, &q)], &[]);
                w.cases(&c, &no, |w, dq| open(w, dp, "xc", &no, |w, x| open(w, dq, "xd", &no, |w, y| {
                    // p = r u and q = r v, and v is smaller than q
                    let pr = by(w, &[&g[0], &g[1]], &pos(&r))?;
                    let natural = |w: &mut Writer, t: &Term, wt: &Fact, x: &Term, nx: &Fact, e: &Fact| -> Done {
                        let f = w.suppose::<()>(&pos(&neg(t)), |w, h| {
                            let f = w.lemma("posMul", &[&r, &neg(t)], &[&pr, h]);
                            let l = w.lemma("natNn", &[x], &[nx]);
                            let l = w.rule_rw("uc", &nn(&name("uc")), e, &l);
                            let f = w.recast("Pos", &f, &neg(&times(&r, t)));
                            Ok(w.lemma("nnClash", &[&times(&r, t)], &[&l, &f]))
                        })?;
                        let rt = w.lemma("wholeReal", &[t], &[wt]);
                        let l = w.lemma("nnContrary", &[t], &[&rt, &f]);
                        Ok(w.lemma("wholeNat", &[t], &[wt, &l]))
                    };
                    let (nu, nv) = (natural(w, &u, &x[0], &p, &h[0], &x[1])?, natural(w, &v, &y[0], &q, &h[1], &y[1])?);
                    let zv = w.deny::<()>(&zero(&v), |w, z| { let e = by(w, &[&y[1], z], &zero(&q))?; Ok(w.clash(&e, &h[2], &no)) })?;
                    // (r u)^2 = k (r v)^2
                    let e = w.rule_rw("uc", &eq(&power(&name("uc"), &two), &times(&k, &power(&q, &two))), &x[1], &h[3]);
                    let e = w.rule_rw("uc", &eq(&power(&times(&r, &u), &two), &times(&k, &power(&name("uc"), &two))), &y[1], &e);
                    let d = minus(&power(&u, &two), &times(&k, &power(&v, &two)));
                    let e = by(w, &[&e], &zero(&times(&times(&r, &r), &d)))?;
                    let zr = w.lemma("posNotZero", &[&r], &[&pr]);
                    let zr = w.lemma("mulNotZero", &[&r, &r], &[&zr, &zr]);
                    let e = w.lemma("cancel", &[&times(&r, &r), &d], &[&zr, &e]);
                    let e = w.lemma("zeroSub", &[&power(&u, &two), &times(&k, &power(&v, &two))], &[&e]);
                    // q - v = (r - 1) v is above 0, so v is at most q - 1
                    let nnv = w.lemma("natNn", &[&v], &[&nv]);
                    let c = w.lemma("nnCases", &[&v], &[&nnv]);
                    let pv = w.cases(&c, &pos(&v), |w, h| if h.says == pos(&v) { Ok(h.clone()) } else { Ok(w.clash(h, &zv, &pos(&v))) }, |w, h| if h.says == pos(&v) { Ok(h.clone()) } else { Ok(w.clash(h, &zv, &pos(&v))) })?;
                    let f = w.lemma("posMul", &[&minus(&r, &number(1)), &v], &[&g[1], &pv]);
                    let s = by(w, &[&y[1]], &eq(&times(&minus(&r, &number(1)), &v), &minus(&q, &v)))?;
                    let f = w.rule_rw("uc", &pos(&name("uc")), &s, &f);
                    let wq = w.lemma("natWhole", &[&q], &[&h[1]]);
                    let wd = by(w, &[&wq, &y[0]], &whole(&minus(&q, &v)))?;
                    let f = w.lemma("wholeStrict", &[&minus(&q, &v)], &[&wd, &f]);
                    let low = w.lemma("nnAdd", &[&minus(&minus(&q, &v), &number(1)), &minus(&plus(&n, &number(1)), &q)], &[&f, &h[4]]);
                    let low = w.recast("0<=", &low, &minus(&n, &v));
                    let f = w.rule_sp(i, &[&u, &v]);
                    Ok(w.rule_mp(&f, &[&nu, &nv, &zv, &e, &low]))
                })), |w, no_q| { let f = w.right(&not(&div(&r, &p)), no_q); first(w, f) })
            }, |w, no_p| { let f = w.left(no_p, &not(&div(&r, &q))); first(w, f) })
        }))?;
        let f = w.rule_sp(&f, &[&p, &q]);
        let z = w.lemma("nnZero", &[], &[]);
        let z = w.recast("0<=", &z, &minus(&q, &q));
        Ok(w.rule_mp(&f, &[&g[3], &g[4], &g[5], &g[6], &z]))
    });
}
