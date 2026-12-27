//! Laws and mistakes that have a name. Whether one holds is not written here: the table of its statement says it.
use crate::stmt;
use crate::work::{findings, text};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// Names, statements (`given; given / conclusion` for a way to conclude), what they say.
const LAWS: &[(&str, &[&str], &str)] = &[
    ("De Morgan's laws|de morgan laws|de morgans laws|de morgan's law|de morgans law|de morgan law|de morgan|demorgan's laws|demorgan's law|demorgans law|demorgan law|demorgan", &["not (p and q) iff not p or not q", "not (p or q) iff not p and not q"], "\"Not both\" means that at least one is false, and \"neither\" that both are false. For sets: what lies outside A ∩ B lies outside A or outside B"),
    ("modus ponens|affirming the antecedent", &["p implies q; p / q"], "From \"if p, then q\" and p follows q"),
    ("modus tollens|denying the consequent", &["p implies q; not q / not p"], "From \"if p, then q\" and \"not q\" follows \"not p\""),
    ("hypothetical syllogism|chain rule of logic", &["p implies q; q implies r / p implies r"], "From \"if p, then q\" and \"if q, then r\" follows \"if p, then r\""),
    ("disjunctive syllogism", &["p or q; not p / q"], "If one of two holds and it is not the first, it is the second"),
    ("resolution rule|resolution", &["p or q; not p or r / q or r"], "Two statements with p and with \"not p\" give one without p. Programs that prove things work with it"),
    ("affirming the consequent|converse error", &["p implies q; q / p"], "A mistake: from \"if it rains, the street is wet\" and a wet street it does not follow that it rains"),
    ("denying the antecedent|inverse error", &["p implies q; not p / not q"], "A mistake: from \"if it rains, the street is wet\" and dry weather it does not follow that the street is dry"),
    ("law of excluded middle|excluded middle|tertium non datur", &["p or not p"], "A statement is true or it is false"),
    ("law of noncontradiction|law of non-contradiction|non-contradiction|principle of contradiction", &["not (p and not p)"], "No statement is true and false at once"),
    ("double negation|law of double negation", &["not not p iff p"], "Not not p is p"),
    ("distributive laws of logic|distributive law of logic", &["p and (q or r) iff (p and q) or (p and r)", "p or (q and r) iff (p or q) and (p or r)"], "\"And\" can be multiplied out over \"or\", and \"or\" over \"and\""),
    ("absorption law|absorption laws|law of absorption", &["p or (p and q) iff p", "p and (p or q) iff p"], "What contains p already gains nothing from it"),
    ("idempotent laws|idempotent law|idempotence", &["p and p iff p", "p or p iff p"], "To say it twice is to say it once"),
    ("law of contraposition|contraposition", &["(p implies q) iff (not q implies not p)"], "\"If p, then q\" says the same as \"if not q, then not p\""),
    ("material implication", &["(p implies q) iff (not p or q)"], "\"If p, then q\" is false only where p is true and q is false, so a false p makes it true"),
    ("exportation|law of exportation|currying in logic", &["(p and q implies r) iff (p implies (q implies r))"], "Two conditions at once are the same as one after the other"),
    ("principle of explosion|ex falso quodlibet|explosion principle", &["p; not p / q"], "From a contradiction everything follows"),
    ("reductio ad absurdum|proof by contradiction", &["not p implies q; not p implies not q / p"], "What leads to a contradiction is false, so its opposite is true"),
    ("Peirce's law|peirces law|peirce law", &["((p implies q) implies p) implies p"], "It holds although no \"not\" is in it"),
    ("if and only if|biconditional|biconditional statement", &["(p iff q) iff ((p implies q) and (q implies p))"], "\"p if and only if q\" says two things at once: if p, then q, and if q, then p. It is true where both are true or both are false"),
    ("exclusive or|exclusive disjunction", &["(p xor q) iff ((p or q) and not (p and q))"], "One of the two and not both. The \"or\" of logic allows both, unless somebody adds \"but not both\""),
    ("inclusive or", &["(p or q) iff not (not p and not q)"], "At least one of the two, and perhaps both. This is what \"or\" means in logic"),
    ("consensus theorem|consensus law", &["(p and q) or (not p and r) or (q and r) iff (p and q) or (not p and r)"], "The part q ∧ r can go: whether p is true or false, one of the other two covers it"),
];
fn row(t: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> {
    let t = t.trim().trim_end_matches(['?', '.']).to_lowercase().replace('’', "'");
    let t = ["the ", "a "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    LAWS.iter().find(|l| l.0.split('|').any(|n| n.eq_ignore_ascii_case(t)))
}
pub fn read(t: &str) -> Option<Expr> {
    // "resolution" alone is one of a screen
    if matches!(t.trim().to_lowercase().as_str(), "resolution" | "explosion principle" | "de morgan" | "idempotence" | "if and only if") { return None }
    row(t).map(|l| Expr::call("LogicLaw", vec![text(name(l.0))]))
}
pub fn known(t: &str) -> Option<Expr> {
    row(t).map(|l| text(name(l.0)))
}
fn name(all: &str) -> &str {
    all.split('|').next().unwrap_or(all)
}
pub fn names(f: &mut dyn FnMut(&str)) {
    LAWS.iter().flat_map(|l| l.0.split('|')).for_each(f)
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| row(t).is_some())
}
pub fn is_call(e: &Expr) -> bool {
    e.args_of("LogicLaw").is_some()
}
/// The law or the mistake of this form, whatever the letters are and in whatever order things are given.
pub fn called(given: &[stmt::S], end: &stmt::S, n: usize) -> Option<&'static str> {
    use stmt::S;
    if n > 3 { return None }
    let part = |t: &str| stmt::statement(t).map(|r| r.is.expr(&r.names));
    let ways: &[&[usize]] = match n { 1 => &[&[0]], 2 => &[&[0, 1], &[1, 0]], _ => &[&[0, 1, 2], &[0, 2, 1], &[1, 0, 2], &[1, 2, 0], &[2, 0, 1], &[2, 1, 0]] };
    LAWS.iter().find(|l| l.1.iter().filter_map(|s| s.split_once(" / ")).any(|(g, c)| {
        let g: Vec<&str> = g.split("; ").collect();
        g.len() == given.len() && ways.iter().any(|w| {
            let names: Vec<String> = w.iter().map(|k| ["p", "q", "r"][*k].to_string()).collect();
            let own = |s: &S| s.expr(&names);
            g.iter().all(|t| part(t).is_some_and(|t| given.iter().any(|s| own(s) == t))) && part(c) == Some(own(end))
        })
    })).map(|l| name(l.0))
}
/// The statement that has to be always true, and how it is written.
fn whole(s: &str) -> Option<(bool, String)> {
    let one = |t: &str| stmt::statement(t).map(|r| r.is.text(&r.names, false));
    let (all, shown) = match s.split_once(" / ") {
        Some((given, end)) => {
            let given: Vec<&str> = given.split("; ").collect();
            (format!("({}) implies ({end})", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join(" and ")), format!("{} ⊢ {}", given.iter().map(|g| one(g)).collect::<Option<Vec<_>>>()?.join(", "), one(end)?))
        }
        None => (s.to_string(), one(s)?),
    };
    let r = stmt::statement(&all)?;
    Some((stmt::rows(&r.is, r.names.len()).iter().all(|b| *b), shown))
}
pub fn law(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(l) = a[0].as_str().and_then(row) else { return cx.refuse(No::Input, say!("No law of logic is known here by the name {n}", n = a[0])) };
    cx.spend(1000)?;
    let Some(v) = l.1.iter().map(|s| whole(s)).collect::<Option<Vec<_>>>() else { return cx.refuse(No::Unsupported, "This law could not be read") };
    let holds = v.iter().all(|x| x.0);
    let figures: Vec<(String, Expr)> = v.iter().enumerate().map(|(k, x)| (if v.len() > 1 { format!("Law {}", k + 1) } else if holds { "In signs".into() } else { "The mistake in signs".into() }, text(x.1.as_str()))).chain([("Checked".to_string(), text(if holds { "true in every case" } else { "not true in every case" }))]).collect();
    findings("LogicLaw", &[text(name(l.0))], l.2.into(), figures.iter().map(|f| (f.0.as_str(), f.1.clone())).collect())
}
#[test]
fn laws_hold_and_mistakes_do_not() {
    for l in LAWS {
        for s in l.1 { assert_eq!(whole(s).expect(s).0, !l.2.starts_with("A mistake"), "{}", l.0) }
    }
}
