//! Tests written in the language: `VerificationTest`, and `TestReport` for a list or a file of them.
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out, Resume};
use crate::{Cx, Kind, Refusal, Stop};
use quod_expr::{sym, Expr};

type R = Result<Out, Stop>;

pub(super) const FUNCTIONS: &[Function] = &[
    f("VerificationTest", "VerificationTest[e, v] tests whether e gives v, and VerificationTest[e] whether it gives True; a third argument lists the messages expected").attrs(HOLD_COMPLETE).args(1, usize::MAX).run(Exact, test)
        .examples(&[("VerificationTest[1+1,2][\"Outcome\"]", "\"Success\""), ("VerificationTest[1+1,3][\"Outcome\"]", "\"Failure\"")]),
    f("TestResultObject", "what VerificationTest gives; t[\"Outcome\"] is \"Success\" or says what is wrong").args(1, 1).on_head(property),
    f("TestReport", "TestReport[{t1, t2}] counts the tests that succeeded, and TestReport[\"file\"] runs those of a file").args(1, 1).run(Exact, |cx, a| {
        if a[0].as_str().is_some() {
            cx.kernel()?.session().tests = Some(vec![]);
            return Ok(Out::Then(Expr::call("Get", vec![a[0].clone()]), Box::new(Collected)));
        }
        let v = a[0].args_if(sym::LIST).map_or(vec![a[0].clone()], |v| v.to_vec());
        if v.iter().any(|t| t.args_of("TestResultObject").is_none()) {
            return if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "TestReport needs a list of tests such as VerificationTest[1 + 1, 2], or the name of a file with tests") };
        }
        report(cx, v)
    }).examples(&[("TestReport[{VerificationTest[1+1,2]}][\"AllTestsSucceeded\"]", "True")]),
    f("TestReportObject", "what TestReport gives; r[\"TestsSucceededCount\"] is how many tests succeeded").args(1, 1).on_head(property),
    f("BeginTestSection", "BeginTestSection[t] begins a part of a file of tests").args(0, 2).run(Exact, |_, _| Ok(Out::Done(Expr::null()))),
    f("EndTestSection", "EndTestSection[] ends a part of a file of tests").args(0, 0).run(Exact, |_, _| Ok(Out::Done(Expr::null()))),
];

fn object(name: &str, v: Vec<(&str, Expr)>) -> Expr {
    Expr::call(name, vec![Expr::association(v.into_iter().map(|(k, v)| (Expr::str(k), v)))])
}
/// `t["Outcome"]`
fn property(cx: &mut Cx, h: &Expr, a: &[Expr]) -> R {
    let ([of], [k]) = (h.args(), a) else { return Ok(Out::Same) };
    let Some(of) = of.as_assoc() else { return Ok(Out::Same) };
    let names = || Expr::list((0..of.len()).filter_map(|i| of.nth(i)).map(|x| x.0.clone()).collect());
    match of.get(k) {
        Some(v) => Ok(Out::Done(v.clone())),
        None if k.as_str() == Some("Properties") => Ok(Out::Done(names())),
        None => cx.refuse(Kind::Input, format!("{} is not one of the properties {}", k.text(60).0, names())),
    }
}
/// The value of `e`, or why there is none, and the messages that were sent on the way. Nothing of it is shown.
fn heard(cx: &mut Cx, e: &Expr) -> Result<(Result<Expr, Refusal>, Vec<Expr>), Stop> {
    let st = cx.st_mut();
    let (notes, noted, named) = (st.notes.len(), st.noted, st.named.len());
    let r = cx.attempt(e, u64::MAX)?;
    let st = cx.st_mut();
    let names = st.named.split_off(named.min(st.named.len())).into_iter().map(|m| Expr::fn1(sym::HOLD_FORM, m.0)).collect();
    st.notes.truncate(notes);
    st.noted = noted;
    Ok((r, names))
}
fn test(cx: &mut Cx, a: &[Expr]) -> R {
    let is_option = |x: &&Expr| x.args_if(sym::RULE).is_some_and(|r| ["TestID", "SameTest", "TimeConstraint", "MemoryConstraint", "MetaInformation"].iter().any(|n| r[0].is_sym(n)));
    let n = a.iter().skip(1).position(|x| is_option(&x)).map_or(a.len(), |k| k + 1);
    let option = |name: &str| a[n..].iter().filter(is_option).find(|r| r.args()[0].is_sym(name)).map(|r| r.args()[1].clone());
    let same = option("SameTest").unwrap_or_else(|| Expr::symbol(sym::SAMEQ));
    let id = option("TestID").map_or(Ok(Expr::sym("None")), |t| cx.value(&t))?;
    if n > 3 {
        return cx.refuse(Kind::Input, "VerificationTest takes what is tested, what it should give, and the messages it should send, then options such as TestID -> \"sum\"");
    }
    let input = match option("TimeConstraint") {
        Some(t) => Expr::call("TimeConstrained", vec![a[0].clone(), t]),
        None => a[0].clone(),
    };
    let (got, sent) = heard(cx, &input)?;
    let want = a.get(1).filter(|_| n > 1).map_or(Ok(Expr::bool(true)), |w| cx.value(w))?;
    let expected: Vec<Expr> = match a.get(2).filter(|_| n > 2) {
        None => vec![],
        Some(m) => m.args_if(sym::LIST).unwrap_or(std::slice::from_ref(m)).iter().map(|m| Expr::fn1(sym::HOLD_FORM, m.clone())).collect(),
    };
    let names = |v: &[Expr]| v.iter().map(|m| super::session::message_name(&m.args()[0])).collect::<Vec<_>>();
    let (outcome, value) = match got {
        Err(r) => ("Error", Expr::call("Failure", vec![Expr::str("Refused"), Expr::association([(Expr::str("MessageTemplate"), Expr::str(r.text))])])),
        Ok(v) => {
            let fits = cx.value(&Expr::apply(same, vec![v.clone(), want.clone()]))?.is(sym::TRUE);
            (if !fits { "Failure" } else if names(&sent) != names(&expected) { "MessagesFailure" } else { "Success" }, v)
        }
    };
    let held = |e: &Expr| Expr::fn1(sym::HOLD_FORM, e.clone());
    let t = object("TestResultObject", vec![
        ("TestID", id), ("Outcome", Expr::str(outcome)), ("Input", held(&a[0])), ("ExpectedOutput", held(&want)), ("ActualOutput", held(&value)), ("ExpectedMessages", Expr::list(expected)), ("ActualMessages", Expr::list(sent)),
    ]);
    if let Some(v) = &mut cx.kernel()?.session().tests {
        v.push(t.clone());
    }
    Ok(Out::Done(t))
}
fn report(cx: &mut Cx, v: Vec<Expr>) -> R {
    cx.spend(16 * v.len() as u64)?;
    let outcome = |t: &Expr| t.args()[0].as_assoc().and_then(|a| a.get(&Expr::str("Outcome"))?.as_str().map(str::to_string)).unwrap_or_default();
    let count = |o: &str| v.iter().filter(|t| outcome(t) == o).count();
    let n = |k: usize| Expr::from(k as i64);
    let good = count("Success");
    let r = vec![
        ("TestsSucceededCount", n(good)), ("TestsFailedCount", n(v.len() - good)), ("TestsFailedWrongResultsCount", n(count("Failure"))), ("TestsFailedWithMessagesCount", n(count("MessagesFailure"))),
        ("TestsFailedWithErrorsCount", n(count("Error"))), ("AllTestsSucceeded", Expr::bool(good == v.len())), ("TestResults", Expr::association(v.iter().enumerate().map(|(k, t)| (n(k + 1), t.clone())))),
    ];
    Ok(Out::Done(object("TestReportObject", r)))
}
/// The file with the tests was read.
struct Collected;
impl Resume for Collected {
    fn resume(self: Box<Self>, cx: &mut Cx, _: Expr) -> R {
        let v = cx.kernel()?.session().tests.take().unwrap_or_default();
        report(cx, v)
    }
    fn looks(&self) -> bool {
        false
    }
}
