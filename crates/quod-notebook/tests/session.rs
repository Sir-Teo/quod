//! The running of notebooks, tested without the engine. The stand-in evaluator keeps
//! definitions and substitutes them, and records every request it gets.
use quod_expr::{parse, Expr};
use quod_notebook::session::plain_reader;
use quod_notebook::*;
use std::collections::HashMap;

#[derive(Default)]
struct Toy {
    vars: HashMap<String, Expr>,
    last: Option<Expr>,
    asked: Vec<String>,
}
impl Toy {
    fn value(&self, e: &Expr) -> Expr {
        let mut e = e.clone();
        for _ in 0..50 {
            let mut f = e.clone();
            for (n, v) in &self.vars {
                f = match n.strip_suffix("[]") {
                    // one-argument functions
                    Some(h) => rewrite(&f, h, v),
                    None => f.subst_raw(&Expr::sym(n), v),
                };
            }
            if f == e {
                break;
            }
            e = f;
        }
        add(&e)
    }
}
fn rewrite(e: &Expr, h: &str, body: &Expr) -> Expr {
    match e.args_of(h) {
        Some([x]) => body.subst_raw(&Expr::sym("x"), &rewrite(x, h, body)),
        _ if e.is_atom() => e.clone(),
        _ => Expr::apply(e.clone_head(), e.args().iter().map(|a| rewrite(a, h, body)).collect()),
    }
}
trait Head {
    fn clone_head(&self) -> Expr;
}
impl Head for Expr {
    fn clone_head(&self) -> Expr {
        if let quod_expr::Node::Fn(h, _) = self.node() { h.clone() } else { self.clone() }
    }
}
/// Integer sums and products, enough to tell results apart.
fn add(e: &Expr) -> Expr {
    if e.is_atom() {
        return e.clone();
    }
    let a: Vec<Expr> = e.args().iter().map(add).collect();
    let n: Option<Vec<i64>> = a.iter().map(|x| x.as_i64()).collect();
    match (e.head_name(), n) {
        (Some("Plus"), Some(n)) => Expr::from(n.iter().sum::<i64>()),
        (Some("Times"), Some(n)) => Expr::from(n.iter().product::<i64>()),
        (Some("Identity"), _) => a[0].clone(),
        _ => Expr::apply(e.clone_head(), a),
    }
}
impl Evaluator for Toy {
    fn ask(&mut self, text: &str) -> Reply {
        self.asked.push(text.into());
        let e = parse(text).unwrap();
        if let Some([l, r]) = e.args_of("Set") {
            let v = if r.args_of("Out").is_some() { self.last.clone().unwrap() } else { self.value(r) };
            self.vars.insert(l.to_string(), v.clone());
            self.last = Some(v.clone());
            return Output::value(v.to_string()).into();
        }
        if let Some([l, r]) = e.args_of("SetDelayed") {
            self.vars.insert(format!("{}[]", l.head_name().unwrap()), r.clone());
            return Output { words: Some("Done".into()), ..Output::default() }.into();
        }
        if let Some(a) = e.args_of("Clear") {
            for x in a {
                self.vars.remove(&x.to_string());
                self.vars.remove(&format!("{x}[]"));
            }
            return Output { words: Some("Done".into()), ..Output::default() }.into();
        }
        if e.head_name() == Some("Fail") {
            return Output::error("It failed").into();
        }
        let v = self.value(&e);
        self.last = Some(v.clone());
        Output::value(v.to_string()).into()
    }
    fn reset(&mut self) {
        let asked = std::mem::take(&mut self.asked);
        *self = Toy { asked, ..Toy::default() };
    }
}

struct Lab {
    s: Session,
    t: Toy,
}
impl Lab {
    fn new(mode: Mode, cells: &[&str]) -> Lab {
        let mut n = Notebook { mode, ..Notebook::default() };
        for c in cells {
            let (k, t) = c.strip_prefix("slider ").map_or((Kind::Code, *c), |t| (Kind::Slider, t));
            n.push(k, t);
        }
        Lab { s: Session::new(n, plain_reader), t: Toy::default() }
    }
    fn all(&mut self) -> &mut Lab {
        self.s.request_all();
        self.go()
    }
    fn go(&mut self) -> &mut Lab {
        assert!(self.s.run_with(&mut self.t, || true));
        assert!(!self.s.is_busy());
        self
    }
    fn run(&mut self, k: usize) -> &mut Lab {
        let id = self.s.notebook().cells[k].id.clone();
        self.s.request(&[&id], true);
        self.go()
    }
    fn set(&mut self, k: usize, t: &str) -> &mut Lab {
        let id = self.s.notebook().cells[k].id.clone();
        self.s.edit(Edit::Source { id, text: t.into() }).unwrap();
        self
    }
    /// The last result or error of every cell.
    fn see(&self) -> Vec<String> {
        self.s.notebook().cells.iter().map(|c| c.outputs.last().map_or("".into(), |o| o.error.clone().map(|e| format!("! {e}")).or(o.result.clone()).unwrap_or_default())).collect()
    }
    fn status(&mut self) -> String {
        (0..self.s.notebook().cells.len()).map(|k| self.s.status(k).name()).collect::<Vec<_>>().join(" ")
    }
    fn asked(&mut self) -> Vec<String> {
        std::mem::take(&mut self.t.asked)
    }
}
const R: Mode = Mode::Reactive;

#[test]
fn order_on_the_page_does_not_matter() {
    let mut l = Lab::new(R, &["b = a + 1", "a = 2", "a b"]);
    assert_eq!(l.all().see(), ["3", "2", "6"]);
    assert_eq!(l.status(), "fresh fresh fresh");
    assert_eq!(l.s.graph().deps, [vec![1], vec![], vec![0, 1]]);
}
#[test]
fn only_what_is_affected_runs_again() {
    let mut l = Lab::new(R, &["a = 2", "b = 10", "a + 1", "b + 1", "a b"]);
    l.all();
    l.asked();
    l.set(0, "a = 5");
    assert_eq!(l.status(), "stale fresh stale fresh stale");
    assert_eq!(l.run(0).see(), ["5", "10", "6", "11", "50"]);
    assert_eq!(l.asked(), ["Clear[a]", "Set[a,5]", "Plus[5,1]", "Times[5,10]"]);
}
#[test]
fn exact_values_are_written_into_the_question() {
    let mut l = Lab::new(R, &["a = 2", "b = 3; c = 4", "q = x", "a + b + c", "F[a, {b, 1, c}] + G[a, c]", "k = a + b", "g[x] := a x", "a q"]);
    l.all();
    let q = l.asked();
    for t in ["Plus[2,3,4]", "Plus[F[2,List[b,1,c]],G[2,c]]", "Plus[2,3]", "SetDelayed[g[x],Times[a,x]]", "Times[2,x]"] {
        assert!(q.iter().any(|x| x == t), "{t}: {q:?}");
    }
}
#[test]
fn a_function_carries_the_names_it_uses() {
    let mut l = Lab::new(R, &["f[x] := c x", "c = 3", "f[2]"]);
    assert_eq!(l.all().see()[2], "6");
    l.asked();
    l.set(1, "c = 4").run(1);
    assert_eq!(l.see()[2], "8");
    // f itself did not have to be defined again
    assert!(!l.asked().iter().any(|t| t.starts_with("SetDelayed")));
}
#[test]
fn undoing_brings_results_back_without_running() {
    let mut l = Lab::new(R, &["a = 2", "a + 1"]);
    l.all();
    l.set(0, "a = 7").run(0);
    assert_eq!(l.see(), ["7", "8"]);
    l.asked();
    assert!(l.s.undo());
    l.s.request_all();
    assert_eq!(l.go().see(), ["2", "3"]);
    assert_eq!(l.asked(), Vec::<String>::new());
    // The engine still holds a = 7, and must be told before the next use
    l.set(1, "a + 2").run(1);
    assert_eq!(l.see(), ["2", "4"]);
    assert!(l.s.redo() == false && l.s.undo() && l.s.can_undo() == (false, true));
}
#[test]
fn a_name_has_one_home() {
    let mut l = Lab::new(R, &["a = 1", "a = 2", "a + 1", "5"]);
    let v = l.all().see();
    assert!(v[0].starts_with("! a is set here and also in the cell “a = 2”") && v[1].contains("also in"), "{v:?}");
    assert!(v[2].contains("Not run, because it needs"), "{v:?}");
    assert_eq!(v[3], "5");
    // Removing one of the two repairs everything
    let id = l.s.notebook().cells[1].id.clone();
    l.s.edit(Edit::Remove { id }).unwrap();
    assert_eq!(l.run(0).see(), ["1", "2", "5"]);
    // and a cell that is gone leaves nothing behind in the engine
    let id = l.s.notebook().cells[0].id.clone();
    l.s.edit(Edit::Remove { id }).unwrap();
    assert_eq!(l.run(0).see(), ["1 + a", "5"].map(|s| parse(s).unwrap().to_string()));
}
#[test]
fn a_new_cell_does_not_run_in_place_of_one_that_is_gone() {
    let mut l = Lab::new(R, &["1 + 1", "2 + 2"]);
    l.s.request_all();
    let id = l.s.notebook().cells[0].id.clone();
    l.s.edit(Edit::Remove { id: id.clone() }).unwrap();
    l.s.edit(Edit::Insert { at: 0, cell: Cell::new(id.clone(), Kind::Code, "3 + 3") }).unwrap();
    assert!(!l.s.waiting().contains(&id));
    assert_eq!(l.s.waiting().len(), 1);
}

#[test]
fn clauses_of_one_function_may_live_apart() {
    let mut l = Lab::new(R, &["g[0] = 1", "g[x_] := x", "g[0] = 5"]);
    let p = l.s.graph().problems.clone();
    assert!(p[0].is_some() && p[2].is_some());
    l.set(2, "g[1] = 5");
    assert!(l.s.graph().problems.iter().all(|p| p.is_none()));
}
#[test]
fn messages_and_options_belong_to_their_function() {
    let mut l = Lab::new(Mode::Reactive, &["g[x_] := h[x, g::few]", "g::few = 2", "g::usage = 5", "g[1]", "Options[g] = 7"]);
    l.all();
    assert_eq!(l.status(), "fresh fresh fresh fresh fresh");
    // Who uses g runs again when something about g changes, and nobody else does
    l.asked();
    l.set(4, "Options[g] = 8").all();
    assert_eq!(l.asked().iter().filter(|t| t.contains("g[1]")).count(), 1);
    // A name with a dollar cannot be renamed
    let mut l = Lab::new(Mode::Reactive, &["$Assumptions = 1", "$Assumptions = 2"]);
    l.all();
    assert!(!l.see().concat().contains("Rename"), "{:?}", l.see());
}
#[test]
fn circles_are_named() {
    let mut l = Lab::new(R, &["a = b + 1", "b = c", "c = a", "a", "1"]);
    let v = l.all().see();
    assert!(v[0].contains("this one needs the cell “b = c”, which needs the cell “c = a”, which needs the cell “a = b + 1”"), "{}", v[0]);
    assert!(v[3].contains("Not run"));
    assert_eq!(v[4], "1");
    // Functions may call each other
    let mut l = Lab::new(R, &["ev[n_] := od[n - 1]", "od[n_] := ev[n - 1]"]);
    assert!(l.s.graph().problems.iter().all(|p| p.is_none()));
    // A name built from its own old value has no meaning outside one cell
    let mut l = Lab::new(R, &["n = 1", "n = n + 1"]);
    assert!(l.s.graph().problems[1].is_some());
}
#[test]
fn hidden_changes_are_found() {
    let mut l = Lab::new(R, &["count = 0", "next[] := (count = count + 1)", "next[]"]);
    let p = l.s.graph().problems.clone();
    assert!(p[0].is_some() && p[1].is_some() && p[2].is_some(), "{p:?}");
    let mut l = Lab::new(R, &["count = 0; next[] := (count = count + 1)", "next[]", "7"]);
    let p = l.s.graph().problems.clone();
    assert!(p[1].as_ref().unwrap().contains("Using next here changes count"), "{p:?}");
    assert!(p[2].is_none());
}
#[test]
fn a_function_that_remembers_is_renewed() {
    // g keeps values computed with the old k, so a new k must define g again
    let mut l = Lab::new(R, &["g[n_] := g[n] = k n", "k = 2", "g[3]"]);
    assert_eq!(l.s.graph().deps[0], [1]);
}
#[test]
fn last_result() {
    let mut l = Lab::new(R, &["3 + 4", "f[x] := x", "% + 1", "%% + %", "%\n% + 1\n%% + %"]);
    assert_eq!(l.all().see(), ["7", "", "8", "15", "31"]);
    l.set(0, "10").run(0);
    assert_eq!(l.see(), ["10", "", "11", "21", "43"]);
    let mut l = Lab::new(R, &["% + 1", "Out[9]"]);
    let v = l.all().see();
    assert!(v[0].contains("no earlier result") && v[1].contains("no Out[9]"));
}
#[test]
fn numbered_results_keep_their_number() {
    let mut l = Lab::new(R, &["5", "6", "%1 + Out[2]"]);
    l.all();
    let nums = |l: &Lab| l.s.notebook().cells.iter().map(|c| c.label.unwrap()).collect::<Vec<_>>();
    assert_eq!(nums(&l), [1, 2, 3]);
    // The third cell could not know its references before they ran; now it can
    l.run(2);
    assert_eq!(l.see()[2], "11");
    l.set(0, "50").run(0);
    assert_eq!((l.see()[2].as_str(), nums(&l)), ("56", vec![1, 2, 3]));
}
#[test]
fn failures_do_not_spread_wrong_answers() {
    let mut l = Lab::new(R, &["a = (1 + ", "a + 1", "b = Fail[]", "b", "2"]);
    let v = l.all().see();
    assert_eq!(v[0], "! This “(” is never closed");
    assert!(v[1].contains("Not run, because it needs the cell “a = (1 +”"), "{}", v[1]);
    assert_eq!(v[2], "! It failed");
    assert!(v[3].contains("needs In["));
    assert_eq!(v[4], "2");
    assert_eq!(l.status(), "failed failed failed failed fresh");
    l.set(0, "a = 1").run(0);
    assert_eq!(l.see()[1], "2");
}
#[test]
fn sliders_are_exact_inputs() {
    let mut l = Lab::new(R, &["slider a = 0.5 from 0 to 1 step 0.1", "f[a]"]);
    l.all();
    assert_eq!(l.t.asked[0], "Set[a,Times[5,Power[10,-1]]]");
    l.set(0, "a = 0.7 from 0 to 1 step 0.1").run(0);
    l.asked();
    l.set(0, "a = 0.5 from 0 to 1 step 0.1").run(0);
    // Back at a position seen before: the slider is set again, the result is remembered
    assert_eq!(l.asked(), ["Clear[a]", "Set[a,Times[5,Power[10,-1]]]"]);
}
#[test]
fn a_change_during_a_run_is_not_lost() {
    let mut l = Lab::new(R, &["slider a = 1 from 0 to 5 step 1", "f[a]"]);
    l.all();
    let id = l.s.notebook().cells[0].id.clone();
    for v in ["2", "3"] {
        l.s.edit(Edit::Source { id: id.clone(), text: format!("a = {v} from 0 to 5 step 1") }).unwrap();
        l.s.request(&[&id], true);
        if v == "2" {
            // Stop in the middle: Set[a,2] has been sent but not answered
            for _ in 0..2 {
                let Some(Action::Ask { text, .. }) = l.s.next_action() else { panic!() };
                if text.starts_with("Clear") {
                    let r = l.t.ask(&text);
                    l.s.reply(r);
                }
            }
        }
    }
    assert_eq!(l.go().see()[1], "f(3)".replace('(', "[").replace(')', "]"));
}
#[test]
fn stopping_and_going_on() {
    let mut l = Lab::new(R, &["a = 2", "a + 1", "a + 2"]);
    l.s.request_all();
    let mut n = 0;
    assert!(!l.s.run_with(&mut l.t, || {
        n += 1;
        n < 2
    }));
    assert_eq!(l.see(), ["2", "! Stopped.", ""]);
    assert_eq!(l.status(), "fresh failed new");
    l.asked();
    // The engine lost a, so it is defined again before use, and cell 1 is not re-reported
    l.run(1);
    assert_eq!((l.asked(), l.see()[1].clone()), (vec!["Set[a,2]".to_string(), "Plus[2,1]".into()], "3".into()));
}
#[test]
fn a_saved_file_knows_what_still_holds() {
    let mut l = Lab::new(R, &["a = 2", "a + 1", "%"]);
    l.all();
    let text = write(l.s.notebook(), Outputs::Keep);
    let mut m = Lab { s: Session::new(quod_notebook::parse(&text).unwrap(), plain_reader), t: Toy::default() };
    assert_eq!(m.status(), "fresh fresh fresh");
    m.all();
    assert_eq!(m.asked(), Vec::<String>::new());
    // A file can claim anything; nothing is built on a claim
    let forged = text.replace("result: 3\n", "result: 999\n");
    let mut m = Lab { s: Session::new(quod_notebook::parse(&forged).unwrap(), plain_reader), t: Toy::default() };
    assert_eq!(m.see()[1], "999");
    assert_eq!(m.run(2).see(), ["2", "3", "3"]);
    // Edited by hand in a text editor
    let text = text.replace("a = 2", "a = 3");
    let mut m = Lab { s: Session::new(quod_notebook::parse(&text).unwrap(), plain_reader), t: Toy::default() };
    assert_eq!(m.status(), "stale stale stale");
    assert_eq!(m.all().see(), ["3", "4", "4"]);
}
#[test]
fn mathematica_order() {
    let mut l = Lab::new(Mode::Sequential, &["a = 1", "a + 1", "a = 10"]);
    assert_eq!(l.all().see(), ["1", "2", "10"]);
    assert_eq!(l.status(), "stale stale fresh".replace("stale stale", "fresh stale"));
    l.run(1);
    assert_eq!(l.see()[1], "11");
    let n: Vec<u32> = l.s.notebook().cells.iter().map(|c| c.label.unwrap()).collect();
    assert_eq!(n, [1, 4, 3]);
    // % is the last thing evaluated, wherever it stands
    l.set(2, "% + 100").run(2);
    assert_eq!(l.see()[2], "111");
    l.set(2, "%2 + 100").run(2);
    assert_eq!(l.see()[2], "102");
}
#[test]
fn a_mark_goes_when_the_change_is_undone() {
    let mut l = Lab::new(Mode::Sequential, &["x + 1", "x = 3", "Clear[x]", "x + 2"]);
    l.run(0);
    assert_eq!(l.status(), "fresh new new new");
    l.run(1);
    assert_eq!(l.status(), "stale fresh new new");
    l.run(3).run(2);
    // Without a meaning x is what it was for the first cell, and not for the last one
    assert_eq!(l.status(), "fresh fresh fresh stale");
    // The same value again, from the same cell and then from another one that says the same
    l.run(1).run(3);
    assert_eq!(l.status(), "stale fresh fresh fresh");
    l.set(1, "x = 4").run(1);
    assert_eq!(l.status(), "stale fresh fresh stale");
    l.set(1, "x = 3").run(1);
    assert_eq!(l.status(), "stale fresh fresh fresh");
    // Cleared and set in one cell is set; a failed cell has settled nothing
    l.set(2, "Clear[x]; x = 5").run(2);
    assert_eq!(l.status(), "stale fresh fresh stale");
    l.set(2, "Clear[x]; Fail[1]").run(2);
    assert_eq!(l.status().split(' ').next(), Some("stale"));
}
#[test]
fn clearing_a_name_breaks_no_other_cell() {
    let mut l = Lab::new(R, &["x + 1", "x = 3", "Clear[x]"]);
    l.all();
    assert_eq!(l.see()[..2], ["4", "3"]);
    assert!(l.see()[2].starts_with("! x has the meaning that"), "{}", l.see()[2]);
    l.set(1, "2").all();
    assert_eq!(l.status(), "fresh fresh fresh");
}
#[test]
fn what_a_name_means_follows_the_order_of_running() {
    let mut l = Lab::new(Mode::Sequential, &["a = 1", "b = a + 1", "b * 10", "f[n_] := n + a", "f[1]"]);
    l.all();
    assert_eq!(l.status(), "fresh fresh fresh fresh fresh");
    // b = a + 1 says something else when a is another number, although its text is the same
    l.set(0, "a = 5").run(0);
    assert_eq!(l.status(), "fresh stale fresh fresh stale");
    l.run(1);
    assert_eq!(l.status(), "fresh fresh stale fresh stale");
    l.set(0, "a = 1").run(0).run(1);
    assert_eq!(l.status(), "fresh fresh fresh fresh fresh");
}
#[test]
fn mathematica_order_recovers_from_a_stop() {
    let mut l = Lab::new(Mode::Sequential, &["a = 1", "a = a + 1", "a"]);
    l.all();
    assert_eq!(l.see()[2], "2");
    l.run(1);
    l.t.reset();
    l.s.lost(Some("Stopped."));
    assert_eq!(l.run(2).see()[2], "3");
}
#[test]
fn edits_come_back_exactly() {
    let mut l = Lab::new(R, &["1", "2", "3"]);
    let first = l.s.notebook().clone();
    let id = |l: &Lab, k: usize| l.s.notebook().cells[k].id.clone();
    let (a, b, c) = (id(&l, 0), id(&l, 1), id(&l, 2));
    for e in [
        Edit::Move { id: a.clone(), to: 2 },
        Edit::Remove { id: b.clone() },
        Edit::Insert { at: 1, cell: Cell::new("new", Kind::Text, "hi") },
        Edit::Kind { id: c.clone(), kind: Kind::Heading(2) },
        Edit::Attr { id: c.clone(), name: "closed".into(), value: Some("yes".into()) },
        Edit::Title("T".into()),
        Edit::Mode(Mode::Sequential),
        Edit::Many(vec![Edit::Remove { id: a.clone() }, Edit::Source { id: c.clone(), text: "z".into() }]),
    ] {
        l.s.edit(e).unwrap();
    }
    let last = l.s.notebook().clone();
    // A compound edit is all or nothing
    assert!(l.s.edit(Edit::Many(vec![Edit::Title("X".into()), Edit::Remove { id: "nope".into() }])).is_err());
    assert_eq!(*l.s.notebook(), last);
    while l.s.undo() {}
    assert_eq!(*l.s.notebook(), first);
    while l.s.redo() {}
    assert_eq!(*l.s.notebook(), last);
    // Typing is undone in one step
    for t in ["a", "ab", "abc"] {
        l.s.edit(Edit::Source { id: "new".into(), text: t.into() }).unwrap();
    }
    l.s.undo();
    assert_eq!(*l.s.notebook(), last);
}

/// Random notebooks: running after each of many edits gives what a fresh run of the final
/// text gives. This is the promise of the reactive mode.
#[test]
fn reactive_results_never_depend_on_history() {
    let mut x = 12345u64;
    let mut rnd = |n: usize| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as usize % n
    };
    let names = ["a", "b", "c", "d"];
    for round in 0..120 {
        let make = |rnd: &mut dyn FnMut(usize) -> usize| -> String {
            let (p, k) = (rnd(4), rnd(9));
            let q = names[(p + 1 + rnd(3)) % 4]; // a = a + 1 never ends
            let p = names[p];
            match rnd(8) {
                0..=2 => format!("{p} = {q} + {k}"),
                3 | 4 => format!("{p} = {k}"),
                5 => format!("f[x] := x + {q}"),
                6 => format!("f[{p}] + {k}"),
                _ => format!("{p} {q} + %"),
            }
        };
        let cells: Vec<String> = (0..6).map(|_| make(&mut rnd)).collect();
        let mut l = Lab::new(R, &cells.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        l.all();
        for _ in 0..8 {
            let n = l.s.notebook().cells.len();
            match rnd(6) {
                0 if n > 2 => {
                    let id = l.s.notebook().cells[rnd(n)].id.clone();
                    l.s.edit(Edit::Remove { id }).unwrap();
                }
                1 => {
                    let id = l.s.notebook().fresh_id(&Kind::Code);
                    let t = make(&mut rnd);
                    l.s.edit(Edit::Insert { at: rnd(n + 1), cell: Cell::new(id, Kind::Code, t) }).unwrap();
                }
                2 => {
                    l.s.undo();
                }
                3 => {
                    l.t.reset();
                    l.s.lost(None);
                }
                _ => {
                    let t = make(&mut rnd);
                    let k = rnd(n);
                    l.set(k, &t);
                }
            }
            // Often edit several times between runs, and sometimes during one
            if rnd(3) > 0 {
                l.s.request_all();
                while let Some(a) = l.s.next_action() {
                    if rnd(6) == 0 {
                        let k = rnd(l.s.notebook().cells.len());
                        let t = make(&mut rnd);
                        l.set(k, &t);
                        if rnd(2) == 0 {
                            let id = l.s.notebook().cells[k].id.clone();
                            l.s.request(&[&id], true);
                        }
                    }
                    let Action::Ask { text, .. } = a else { panic!() };
                    let r = l.t.ask(&text);
                    l.s.reply(r);
                }
            }
        }
        l.all();
        let mut fresh = Lab { s: Session::new(l.s.notebook().without_outputs(), plain_reader), t: Toy::default() };
        fresh.all();
        // Messages may name cells by number, so compare values and whether there was an error
        let plain = |l: &Lab| l.see().into_iter().map(|s| if s.starts_with('!') { "!".into() } else { s }).collect::<Vec<_>>();
        assert_eq!(plain(&l), plain(&fresh), "round {round}\n{}", write(l.s.notebook(), Outputs::Omit));
    }
}
