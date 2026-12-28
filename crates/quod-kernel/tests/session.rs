//! What a session keeps besides definitions: random numbers, contexts, messages, and what the program around the kernel
//! lends it. And what an answer says about itself.
use quod_kernel::*;
use quod_num::work::Limits;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

/// Two packages, a script, and a clock that moves by a second whenever somebody looks at it.
#[derive(Default)]
struct World(AtomicU64);
impl Outside for World {
    fn seconds(&self) -> Option<f64> {
        Some(self.0.fetch_add(1, Relaxed) as f64)
    }
    fn read(&self, name: &str) -> Result<String, String> {
        Ok(match name {
            "Fruit`" => "BeginPackage[\"Fruit`\"]\npeel::usage = \"peel[x] peels x\"\nBegin[\"`Private`\"]\nknife = 3;\n\npeel[x_] :=\n  {x, knife}\nEnd[]\nEndPackage[]\n",
            "Basket`" => "BeginPackage[\"Basket`\", {\"Fruit`\"}]\nfill::usage = \"fills\";\nBegin[\"`Private`\"]\nfill[] := peel[apple]\nEnd[]\nEndPackage[]",
            "script.m" => "(* two lines *)\na = 5;\na^2",
            "bad.m" => "a = (1 +\n",
            "loop.m" => "Get[\"loop.m\"]",
            _ => return Err(format!("There is no file {name}")),
        }
        .to_string())
    }
    fn seed(&self) -> Option<u64> {
        Some(99)
    }
}
fn with_world() -> Kernel {
    let mut k = session();
    k.lend_outside(Arc::new(World::default()));
    k
}
fn ask(k: &mut Kernel, src: &str) -> Record {
    let e = quod_expr::parse(src).unwrap_or_else(|e| panic!("{src}: {}", e.msg));
    k.answer(&e, Limits { units: Some(50_000_000), bytes: Some(1 << 28), ..Default::default() })
}
fn value(k: &mut Kernel, src: &str) -> String {
    ask(k, src).value().map_or_else(|r| format!("{:?}: {}", r.kind, r.text), |v| v.to_string())
}
#[track_caller]
fn all(k: &mut Kernel, t: &[(&str, &str)]) {
    for (q, want) in t {
        assert_eq!(value(k, q), *want, "{q}");
    }
}

#[test]
fn packages_keep_their_names_apart() {
    let mut k = with_world();
    all(&mut k, &[
        ("knife=7", "7"),
        ("Needs[\"Fruit`\"]", "Null"),
        ("peel[pear]", "{pear, 3}"),
        // The name inside the package is another one.
        ("knife", "7"), ("Fruit`Private`knife", "3"),
        ("peel::usage", "\"peel[x] peels x\""),
        ("Context[peel]", "\"Fruit`\""), ("Context[]", "\"Global`\""),
        // A package that has been read is not read again.
        ("Fruit`Private`knife=4;Needs[\"Fruit`\"];peel[1]", "{1, 4}"),
        ("Needs[\"Basket`\"]", "Null"),
        ("fill[]", "{Basket`Private`apple, 4}"),
        ("Needs[\"Vegetable`\"]", "Unsupported: There is no file Vegetable`"),
    ]);
}
#[test]
fn files() {
    let mut k = with_world();
    all(&mut k, &[("Get[\"script.m\"]", "25"), ("a", "5"), ("<<script.m", "25")]);
    for q in ["Get[\"bad.m\"]", "Get[\"loop.m\"]", "Get[\"none.m\"]"] {
        assert!(ask(&mut k, q).value().is_err(), "{q}");
    }
    // The session goes on as if nothing had been.
    all(&mut k, &[("a+1", "6"), ("Context[]", "\"Global`\"")]);
    let r = ask(&mut session(), "Get[\"script.m\"]");
    assert_eq!(r.value().unwrap_err().kind, Kind::Unsupported);
}
#[test]
fn time() {
    let mut k = with_world();
    let r = ask(&mut k, "Timing[1+1]");
    let v = r.value().unwrap();
    assert!(v.at(0).unwrap().as_real().is_some_and(|t| t > 0.0) && v.at(1).unwrap().as_i64() == Some(2));
    // Nobody proves how long something takes, but its value stays what it was.
    assert!(r.grade() == Grade::Checked && ask(&mut k, "Timing[1+1][[2]]").grade() == Grade::Exact);
    // Waiting is no work, but the clock goes on.
    all(&mut k, &[("Timing[Pause[50]][[1]]<49", "True"), ("AbsoluteTiming[Pause[50]][[1]]>=50", "True")]);
    all(&mut k, &[
        ("TimeConstrained[2+2,10^6]", "4"), ("TimeConstrained[While[True],3]", "$Aborted"), ("TimeConstrained[While[True],3,late]", "late"),
        ("n=0;TimeConstrained[While[True,n=n+1],3];n>0", "True"),
        ("MemoryConstrained[1+1,10^6]", "2"),
    ]);
    // A limit inside does not reach further than one outside.
    let r = ask(&mut k, "TimeConstrained[Do[x,{10^12}],Infinity]");
    assert_eq!(r.value().unwrap_err().kind, Kind::Budget);
}
#[test]
fn random_numbers_can_be_had_again() {
    let q = "{RandomReal[1,3],RandomInteger[10^30],RandomChoice[{a,b,c},5],RandomSample[Range[20]]}";
    let mut k = with_world();
    let first = ask(&mut k, q);
    let seed = first.seed().expect("a seed");
    assert!(first.show().contains(&format!("SeedRandom[{seed}]")));
    let second = ask(&mut k, q);
    assert_ne!(first.value().unwrap(), second.value().unwrap());
    // In another session, as the record says.
    let mut l = session();
    value(&mut l, &format!("SeedRandom[{seed}]"));
    assert_eq!(ask(&mut l, q).value().unwrap(), first.value().unwrap());
    value(&mut l, &format!("SeedRandom[{}]", second.seed().unwrap()));
    assert_eq!(ask(&mut l, q).value().unwrap(), second.value().unwrap());
    // A kernel by itself always begins in the same way, and an answer without random numbers has no seed.
    assert_eq!(value(&mut session(), q), value(&mut session(), q));
    assert_eq!(ask(&mut k, "1+1").seed(), None);
}
/// The numbers of the generator from the authors' own program: xoshiro256** started with splitmix64.
#[test]
fn the_even_spread_of_random_numbers() {
    let mut k = session();
    // Each of 1..6 should come about 10000 times: five standard deviations are 456.
    let r = value(&mut k, "SeedRandom[3];MinMax[Values[Counts[RandomInteger[{1,6},60000]]]-10000]");
    let v = quod_expr::parse(&r).unwrap();
    assert!(v.args().iter().all(|x| x.as_i64().is_some_and(|x| x.abs() < 456)), "{r}");
    all(&mut k, &[("Abs[Mean[RandomReal[1,40000]]-1/2]<0.01", "True"), ("Abs[Variance[RandomReal[1,40000]]-1/12]<0.003", "True")]);
}
#[test]
fn messages_and_echo() {
    let mut k = session();
    let said = |k: &mut Kernel, q: &str| ask(k, q).notes().join("|");
    value(&mut k, "f::bad=\"No `1` here\"");
    assert!(said(&mut k, "Message[f::bad,7]").contains("No 7 here"));
    value(&mut k, "Off[f::bad]");
    assert_eq!(said(&mut k, "Message[f::bad,7]"), "");
    value(&mut k, "On[f::bad]");
    assert!(said(&mut k, "Message[f::bad,8]").contains("No 8 here"));
    assert_eq!(said(&mut k, "Echo[2+3]"), ">> 5");
    assert_eq!(said(&mut k, "Echo[2+3,\"sum:\"]"), ">> sum: 5");
}
#[test]
fn unknown_functions_are_named() {
    let mut k = session();
    let notes = |k: &mut Kernel, q: &str| ask(k, q).show();
    assert!(notes(&mut k, "Frobnicate[3]").contains("Frobnicate is not a function that is known here"));
    assert!(notes(&mut k, "1+Totl[{1,2}]").contains("Perhaps Total was meant"));
    assert!(value(&mut k, "Frobnicate[3][[2]]").contains("Frobnicate is not a function that is known here"));
    for q in ["Frobnicate[3][[1]]", "First[Frobnicate[3]]", "Length[Frobnicate[3]]+1"] {
        assert!(notes(&mut k, q).contains("Frobnicate is not a function that is known here"), "{q}");
    }
    // Not for names in small letters, for the user's own functions, and for data.
    value(&mut k, "Tax[x_Integer]:=x/5");
    for q in ["f[3]", "Tax[y]", "F[3]", "{1,2}", "a->b", "Hold[Mean[x]]", "First[f[3]]", "First[Tax[y]]", "Failure[\"x\",<||>]"] {
        assert!(!notes(&mut k, q).contains("known here"), "{q}");
    }
}
/// Conditions speak about names. Those about the variable of a definition or the head of a list speak about nobody.
#[test]
fn conditions_are_about_something() {
    let conds = |src: &str| {
        let mut k = session();
        let l: Vec<&str> = src.split('\n').collect();
        l[..l.len() - 1].iter().for_each(|l| drop(ask(&mut k, l)));
        ask(&mut k, l[l.len() - 1]).conditions().iter().map(|c| c.pred.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(conds("f[x_]:=1/;x>3\ng[f[x_]]:=held\ng[f[u]]"), ["!u > 3"]);
    assert_eq!(conds("Position[{x,y},_?Positive]"), ["!Positive[x]", "!Positive[y]"]);
    assert_eq!(conds("g[x_]:=1/x\nx*g[x]"), ["x != 0"]);
    // Each one once, and `a != 0` says nothing beside `a > 0`.
    assert_eq!(conds("Assuming[a>0,{a/a,Sqrt[a^2]}]"), ["a > 0"]);
}
#[test]
fn a_question_mark_asks_about_a_name() {
    let e = |s: &str| quod_expr::parse(s).unwrap().to_string();
    assert_eq!(e("?Mean"), "Information[Mean]");
    let mut k = session();
    assert!(value(&mut k, "?Mean").contains("the average"));
    value(&mut k, "sq[x_]:=x^2");
    assert!(value(&mut k, "?sq").contains("sq[x_] := x^2"));
}
#[test]
fn a_file_is_read_statement_by_statement() {
    let all = |s: &str| quod_expr::parse_all(s).map(|v| v.iter().map(|e| e.to_string()).collect::<Vec<_>>());
    assert_eq!(all("a=1\nb=2;\n(* c\n d *)\nf[x_]:=\n x+\n 1\n\n{1,\n2}\n").unwrap(), ["a = 1", "b = 2; Null", "f[x_] := x + 1", "{1, 2}"]);
    assert_eq!(all("").unwrap(), [""; 0]);
    assert!(all("a=1\nb=(2").is_err());
}
