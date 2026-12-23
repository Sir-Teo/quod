//! Loans, savings, interest, inflation, pay.
use crate::finance::*;
use crate::num::{count, eq, fr, group, money, near, pct, r, round_to, show, Num};
use crate::text::Q;
use crate::{Intent, LifeAnswer, Out, Value};
use quod_num::Rat;

pub(crate) const INTENTS: &[Intent] = &[wage, simple_interest, apy, cagr, roi, doubling, inflation, goal, afford, loan, present_value, grow];
const ROUNDED: &str = "Worked out in exact fractions and rounded to the cent only where the notes say so";

fn ans(title: &str, read: impl Into<String>) -> LifeAnswer {
    let mut a = LifeAnswer::new(title, read);
    a.reason = ROUNDED.into();
    a
}
/// Shows an amount that may be an enclosure; both ends round to the same cent.
fn cash(a: LifeAnswer, v: &Num, cur: Option<char>) -> LifeAnswer {
    match v.as_rat() {
        Some(x) => a.cash(x, cur),
        None => {
            let mut a = a;
            a.enclosed();
            a.value = Value::Real(v.clone());
            a.result = both(v, cur);
            a.decimal = Some(v.dec(12));
            if !v.form.is_empty() {
                a.exact = Some(crate::num::pretty(&v.form));
                a.expr = Some(v.form.clone());
            }
            a.note(format!("Rounded to the nearest cent at the very end; before rounding it is {}...", v.dec(12)))
        }
    }
}
fn both(v: &Num, cur: Option<char>) -> String {
    let (a, b) = (money(&v.lo, cur), money(&v.hi, cur));
    if a == b { a } else { format!("{a} or {b}") }
}
fn times(v: &Num, k: &Rat) -> Num {
    v.scale(k, "")
}
fn minus(v: &Num, k: &Rat) -> Num {
    Num { lo: &v.lo - k, hi: &v.hi - k, form: String::new() }
}

// ---------- reading ----------
fn compounding(q: &mut Q) -> Option<Compounding> {
    use Compounding::*;
    const WORDS: &[(&[&str], Compounding)] = &[
        (&["semi annually", "semiannually", "semi annual", "half yearly", "twice a year", "biannually", "semiannual"], Times(2)),
        (&["annually", "yearly", "annual", "once a year", "every year"], Times(1)),
        (&["quarterly", "every quarter"], Times(4)),
        (&["biweekly", "bi weekly", "every 2 weeks", "every two weeks", "fortnightly"], Times(26)),
        (&["monthly", "every month", "each month"], Times(12)),
        (&["weekly", "every week"], Times(52)),
        (&["daily", "every day"], Times(365)),
        (&["continuously", "continuous"], Continuous),
    ];
    for (ws, c) in WORDS {
        for w in *ws {
            for p in [format!("compounded {w}"), format!("compounding {w}"), format!("{w} compounding"), format!("compound {w}"), format!("{w} compounded"), format!("{w} compound interest")] {
                if q.takes(&[&p]) {
                    return Some(*c);
                }
            }
        }
    }
    // A bare "continuously" or "quarterly" can only be about compounding
    if q.takes(&["continuously"]) {
        return Some(Continuous);
    }
    if q.takes(&["quarterly"]) {
        return Some(Times(4));
    }
    None
}
struct Rate {
    v: Rat,
    /// Said to be per month
    monthly: bool,
    /// Said to be an effective yearly rate
    effective: bool,
}
fn rate(q: &mut Q) -> Option<Rate> {
    let i = q.nums().into_iter().find(|&i| q.t[i].pct)?;
    let effective = q.takes(&["apy", "effective annual rate", "effective rate", "ear", "aer"]);
    let v = q.frac(i);
    q.mark(i, 1);
    let monthly = q.at(i + 1, "per month") + q.at(i + 1, "a month") + q.at(i + 1, "monthly interest") + q.at(i + 1, "monthly rate") > 0;
    if monthly {
        q.mark(i + 1, 2);
    }
    for w in ["per year", "a year", "per annum", "each year", "yearly", "annually", "annual"] {
        let n = q.at(i + 1, w);
        q.mark(i + 1, n);
    }
    q.allow(&["interest", "rate", "apr", "annual", "nominal", "fixed", "yearly", "annum"]);
    Some(Rate { v, monthly, effective })
}
/// Length in years.
fn years(q: &mut Q) -> Option<Rat> {
    let s = q.span_if(|s| s.secs.is_zero())?;
    Some(&s.months / r(12) + &s.days / r(365))
}
const MONTHLY: &[&str] = &["a month", "per month", "monthly", "each month", "every month", "/ month", "/ mo", "/ mth", "per mo", "a month?", "month"];
/// An amount paid every month.
fn per_month(q: &mut Q) -> Option<Rat> {
    let i = q.nums().into_iter().find(|&i| !q.t[i].pct && MONTHLY[..9].iter().any(|m| q.at(i + 1, m) > 0))?;
    let n = MONTHLY[..9].iter().map(|m| q.at(i + 1, m)).max()?;
    let v = q.val(i);
    q.mark(i, n + 1);
    Some(v)
}
/// An amount set aside every day, week, fortnight or year: the amount, the word and the name of the period.
fn per_other(q: &mut Q) -> Option<(Rat, &'static str)> {
    const EVERY: &[(&[&str], &str)] = &[
        (&["a week", "per week", "weekly", "each week", "every week", "/ week", "/ wk"], "week"), (&["a day", "per day", "daily", "each day", "every day", "/ day"], "day"),
        (&["a fortnight", "per fortnight", "fortnightly", "each fortnight", "every fortnight", "every two weeks", "every 2 weeks"], "fortnight"), (&["a year", "per year", "yearly", "annually", "each year", "every year", "/ year"], "year"),
    ];
    for i in q.nums() {
        for (ws, name) in EVERY {
            let n = ws.iter().map(|w| q.at(i + 1, w)).max().unwrap_or(0);
            if n > 0 && !q.t[i].pct {
                let v = q.val(i);
                q.mark(i, n + 1);
                return Some((v, name));
            }
        }
    }
    None
}
fn rate_ok(x: &Rate) -> Result<(), String> {
    if x.v.is_neg() {
        Err("I need an interest rate of 0% or more".into())
    } else if x.v > r(10) {
        Err("An interest rate above 1000% looks like a slip, so please check it".into())
    } else {
        Ok(())
    }
}
/// Rate for one month and how it was obtained.
fn month_rate(x: &Rate, c: Option<Compounding>) -> Result<(Num, String), String> {
    if x.monthly {
        return Ok((Num::exact(x.v.clone()), format!("{} each month", pct(&x.v))));
    }
    if x.effective {
        let g = yearly_growth(&(r(1) + &x.v), &r(12))?;
        return Ok((g, format!("the monthly rate that grows to {} in a year", pct(&x.v))));
    }
    match c {
        None | Some(Compounding::Times(12)) => Ok((Num::exact(&x.v / r(12)), format!("{} / 12", pct(&x.v)))),
        Some(c) => {
            let g = c.over(&x.v, &fr(1, 12))?;
            Ok((minus(&g, &r(1)), format!("one month of {} compounded {}", pct(&x.v), c.name())))
        }
    }
}
/// Evaluates at both ends of an enclosed monthly rate; every use below is monotone in the rate.
fn ends(i: &Num, f: impl Fn(&Rat) -> Result<Num, String>) -> Result<Num, String> {
    let a = f(&i.lo)?;
    if i.is_exact() {
        return Ok(a);
    }
    let b = f(&i.hi)?;
    Ok(Num { lo: a.lo.clone().min(b.lo.clone()), hi: a.hi.max(b.hi), form: String::new() })
}
fn whole_months(y: &Rat) -> Result<i64, String> {
    (y * r(12)).to_i64().filter(|n| (1..=1200).contains(n)).ok_or_else(|| "I need a length of 1 month to 100 years, in whole months".into())
}
fn span_text(y: &Rat) -> String {
    let m = y * r(12);
    if y.is_int() { count(y.to_i64().unwrap_or(0), "year") } else if m.is_int() { crate::text::Span { months: m, days: r(0), secs: r(0) }.words() } else { format!("{} years", near(y).trim_start_matches("≈ ")) }
}

// ---------- questions ----------
fn loan(q: &mut Q) -> Out {
    if !q.has(&["mortgage", "loan", "borrow", "borrowed", "borrowing", "finance", "financed", "financing", "amortization", "amortisation", "amortize", "credit card", "debt", "monthly payment", "monthly payments", "pay off", "repay", "repayment", "payoff"]) || q.has(&["afford", "simple interest"]) {
        return None;
    }
    q.claim("a loan");
    let cur = q.cur;
    let house = q.has(&["mortgage", "house", "home"]);
    let want_interest = q.takes(&["total interest", "how much interest", "interest paid", "interest will i pay", "what is the interest", "whats the interest", "interest on", "interest for", "interest cost"]);
    let want_total = !want_interest && q.takes(&["in total", "altogether", "total cost", "total amount", "total paid", "total repaid", "total repayment", "total payment", "total payments", "pay back"]);
    let extra = q.before(&["extra a month", "extra per month", "extra each month", "extra monthly", "extra every month"]).or_else(|| q.has(&["extra", "additional", "overpay", "overpayment"]).then(|| q.after(&["extra", "additional", "overpay", "overpayment"])).flatten());
    if extra.is_some() {
        q.takes(&MONTHLY[..9]);
    }
    let c = compounding(q);
    let down = q.has(&["down payment", "down", "deposit"]).then(|| {
        let i = q.nums().into_iter().find(|&i| ["down", "deposit"].iter().any(|w| q.at(i + 1, w) > 0) || (q.raw(i + 1) == "as" && q.raw(i + 2) == "a" && q.raw(i + 3) == "down"));
        let i = i.or_else(|| {
            let mut p = q.clone();
            p.after_at(&["down payment", "deposit"])
        })?;
        let v = (q.frac(i), q.t[i].pct);
        q.mark(i, 1);
        q.takes(&["down payment", "down", "deposit"]);
        Some(v)
    }).flatten();
    q.takes(&["monthly payments", "monthly payment", "monthly repayment", "monthly repayments", "payment per month", "payments per month"]);
    let mut paying = per_month(q);
    if paying.is_none() && q.has(&["paying", "payments", "payment", "pay"]) && years_absent(q) {
        paying = q.after(&["paying", "payments", "payment", "pay"]);
    }
    let rt = rate(q);
    let term = years(q);
    let price = q.amount();
    q.allow(&["mortgage", "loan", "borrow", "borrowed", "borrowing", "finance", "financed", "financing", "amortization", "amortisation", "amortize", "schedule", "table", "credit", "card", "debt", "monthly", "payment", "payments", "pay", "off", "repay", "repayment", "payoff", "car", "auto", "student", "house", "home", "personal", "year", "years", "over", "term", "and", "month", "each", "long", "paying", "total", "interest", "balance", "take", "bank", "calculator", "per", "will", "cost", "out", "paid", "until", "same", "down", "after", "be"]);
    Some((|| {
        let price = price.ok_or("I need the amount borrowed, for example mortgage 300000 at 6% for 30 years")?;
        let Some(rt) = rt else {
            return Err("I need the interest rate with a percent sign, for example 6%".into());
        };
        rate_ok(&rt)?;
        if price <= r(0) {
            return Err("The amount borrowed must be greater than 0".into());
        }
        let mut p = price.clone();
        let mut head = vec![];
        if let Some((d, share)) = &down {
            let d = if *share { &price * d } else { d.clone() };
            if d >= price || d.is_neg() {
                return Err("The down payment must be less than the price".into());
            }
            p = &price - &d;
            head.push(("Amount borrowed", format!("{} - {} = {}", money(&price, cur), money(&d, cur), money(&p, cur))));
        }
        let (i, how) = month_rate(&rt, c)?;
        let rate_text = format!("{}{}", pct(&rt.v), if rt.monthly { " a month" } else if rt.effective { " effective a year" } else { " a year" });
        if let (Some(pay), None) = (&paying, &term) {
            // How long until it is paid off
            let i = i.as_rat().ok_or("For paying off a debt I need interest charged monthly")?;
            let first = round_to(&(&p * i), 2);
            let Some(s) = schedule(&p, i, pay, 1200) else {
                return Err(if pay <= &first { format!("The first month's interest is {}, so paying {} a month never clears the debt", money(&first, cur), money(pay, cur)) } else { "That would take more than 100 years".into() });
            };
            let n = s.len() as i64;
            let int = s.iter().fold(r(0), |a, l| a + &l.interest);
            let last = &s[s.len() - 1];
            let mut a = ans("Paying off a debt", format!("{} at {rate_text}, paying {} a month", money(&p, cur), money(pay, cur))).rat(&r(n)).words(if n >= 12 { format!("{} ({})", count(n, "month"), crate::text::Span { months: r(n), days: r(0), secs: r(0) }.words()) } else { count(n, "month") });
            for (w, m) in head {
                a = a.step(w, m);
            }
            a = a.step("Interest per month", how).step("First month", format!("{} interest, {} off the debt", money(&s[0].interest, cur), money(&(&s[0].paid - &s[0].interest), cur))).step("Total interest", money(&int, cur)).step("Total paid", money(&(&p + &int), cur));
            return Ok(yearly(a.note(format!("The last payment is {}", money(&last.paid, cur))).note("Interest is rounded to the cent each month, as lenders do").assume("no new borrowing, fees or missed payments"), &s, cur));
        }
        let y = term.ok_or("I need how long the loan lasts, for example for 30 years, or what is paid each month")?;
        if paying.is_some() {
            return Err("I was given both a length and a monthly payment; leave one of them out so I can find it".into());
        }
        let n = whole_months(&y)?;
        let pay = ends(&i, |i| payment(&p, i, n))?;
        let total = times(&pay, &r(n));
        let int = minus(&total, &p);
        let mut a = ans(if house { "Mortgage payment" } else { "Loan payment" }, format!("{}{} borrowed at {rate_text} for {}, repaid in {} equal monthly payments", if want_interest { "the total interest on " } else if want_total { "the total paid on " } else { "" }, money(&p, cur), span_text(&y), n));
        a = if want_interest { cash(a, &int, cur) } else if want_total { cash(a, &total, cur).step("Monthly payment", both(&pay, cur)) } else { cash(a, &pay, cur).unit("a month") };
        for (w, m) in head {
            a = a.step(w, m);
        }
        a = a.step("Interest per month (i)", format!("{how} = {}", if i.is_exact() { near(&i.lo).trim_start_matches("≈ ").to_string() } else { i.dec(8) }));
        if !i.lo.is_zero() {
            a = a.step("Payment = P × i × (1 + i)^n / ((1 + i)^n - 1)", format!("with P = {} and n = {n}: {}", show(&p), both(&pay, cur)));
        }
        a = a.step("Total paid", both(&total, cur)).step("Total interest", both(&int, cur));
        if want_interest && !rt.monthly {
            a = a.alt("As simple interest, with everything repaid at the end", money(&(&p * &rt.v * &y), cur));
        }
        a = a.note("Totals use the unrounded payment; real payments are whole cents, so the last one differs slightly");
        if !rt.monthly && !rt.effective && c.is_none() {
            a = a.note("The yearly rate is divided by 12 and charged monthly, as in the United States and the United Kingdom");
            let e = ends(&month_rate(&Rate { v: rt.v.clone(), monthly: false, effective: true }, None)?.0, |i| payment(&p, i, n))?;
            if !want_interest && !want_total {
                if house {
                    let ca = ends(&month_rate(&rt, Some(Compounding::Times(2)))?.0, |i| payment(&p, i, n))?;
                    a = a.alt("Compounded twice a year, as for fixed mortgages in Canada", format!("{} a month", both(&ca, cur)));
                }
                a = a.alt("If the rate is an effective yearly rate (APY)", format!("{} a month", both(&e, cur)));
            }
        }
        if let Some(i) = i.as_rat() {
            let cents = round_to(&pay.lo, 2);
            if let Some(s) = schedule(&p, i, &cents, n) {
                a = yearly(a, &s, cur);
            }
            if let Some(x) = &extra {
                let base = schedule(&p, i, &cents, n).ok_or("The schedule does not finish")?;
                let fast = schedule(&p, i, &(&cents + x), n).ok_or("The schedule does not finish")?;
                let sum = |s: &[Line]| s.iter().fold(r(0), |a, l| a + &l.interest);
                let saved = sum(&base) - sum(&fast);
                a = ans("Paying extra", format!("{}, plus {} extra each month", a.read_as, money(x, cur))).rat(&r(fast.len() as i64)).words(format!("{} instead of {}, saving {} in interest", crate::text::Span { months: r(fast.len() as i64), days: r(0), secs: r(0) }.words(), span_text(&y), money(&saved, cur)))
                    .step("Regular payment", money(&cents, cur)).step("With the extra", money(&(&cents + x), cur)).step("Interest without the extra", money(&sum(&base), cur)).step("Interest with the extra", money(&sum(&fast), cur)).note("Interest is rounded to the cent each month, as lenders do");
                a = yearly(a, &fast, cur);
            }
        } else if extra.is_some() {
            return Err("Extra payments need interest charged monthly".into());
        }
        Ok(a.assume("the rate stays fixed; taxes, insurance and fees are not included"))
    })())
}
/// No length of time in the text, so "pay 150" is a monthly amount.
fn years_absent(q: &Q) -> bool {
    !(0..q.len()).any(|i| q.span_at(i).is_some())
}
fn yearly(a: LifeAnswer, s: &[Line], cur: Option<char>) -> LifeAnswer {
    let rows = s.chunks(12).enumerate().map(|(k, c)| {
        let sum = |f: &dyn Fn(&Line) -> Rat| money(&c.iter().fold(r(0), |a, l| a + f(l)), cur);
        vec![(k + 1).to_string(), sum(&|l| l.interest.clone()), sum(&|l| &l.paid - &l.interest), money(&c[c.len() - 1].balance, cur)]
    }).collect();
    a.rows(&["Year", "Interest", "Paid off", "Still owed"], rows)
}
fn afford(q: &mut Q) -> Out {
    if !(q.has(&["borrow", "afford", "loan", "mortgage"]) && q.has(&["how much can i borrow", "how much could i borrow", "can i borrow", "can i afford", "afford", "how large a loan", "how big a loan", "how much mortgage", "how much loan", "how much house"])) {
        return None;
    }
    q.claim("the size of loan a payment can repay");
    let cur = q.cur;
    let c = compounding(q);
    let pay = per_month(q).or_else(|| q.after(&["paying", "payment of", "payments of", "pay", "payment"]));
    let rt = rate(q);
    let y = years(q);
    q.allow(&["borrow", "afford", "loan", "mortgage", "large", "big", "house", "pay", "payment", "payments", "paying", "monthly", "over", "year", "term", "month", "and", "home", "of"]);
    Some((|| {
        let pay = pay.ok_or("I need what you can pay each month, for example 1500 a month")?;
        let rt = rt.ok_or("I need the interest rate with a percent sign, for example 6%")?;
        rate_ok(&rt)?;
        let y = y.ok_or("I need how long the loan lasts, for example for 30 years")?;
        let n = whole_months(&y)?;
        let (i, how) = month_rate(&rt, c)?;
        let v = ends(&i, |i| loan_for_payment(&pay, i, n))?;
        Ok(cash(ans("Loan you can repay", format!("the loan repaid by {} a month for {} at {} a year", money(&pay, cur), span_text(&y), pct(&rt.v))), &v, cur).step("Interest per month (i)", how).step("Loan = payment × (1 - (1 + i)^-n) / i", both(&v, cur)).note(format!("You would pay {} in all, of which {} is interest", money(&(&pay * r(n)), cur), both(&Num { lo: &pay * r(n) - &v.hi, hi: &pay * r(n) - &v.lo, form: String::new() }, cur))).assume("the rate stays fixed; this is arithmetic, not what a lender would approve"))
    })())
}
fn simple_interest(q: &mut Q) -> Out {
    if !q.takes(&["simple interest"]) {
        return None;
    }
    q.claim("simple interest");
    let cur = q.cur;
    let rt = rate(q);
    let y = years(q);
    let p = q.amount();
    q.allow(&["over", "and", "year", "principal", "loan", "deposit", "after", "calculate", "amount", "invested"]);
    Some((|| {
        let (Some(p), Some(rt), Some(y)) = (p, rt, y) else { return Err("I need an amount, a rate with a percent sign and a length of time, for example simple interest on 1000 at 5% for 3 years".into()) };
        rate_ok(&rt)?;
        let v = if rt.monthly { &rt.v * r(12) } else { rt.v.clone() };
        let i = &p * &v * &y;
        Ok(ans("Simple interest", format!("simple interest on {} at {} a year for {}", money(&p, cur), pct(&v), span_text(&y))).cash(&i, cur).step("Interest = amount × rate × years", format!("{} × {} × {} {}", show(&p), show(&v), near(&y), eq(&i))).step("Amount with interest", money(&(&p + &i), cur)).alt("If interest is added yearly and earns interest itself", both(&minus(&times(&Compounding::Times(1).over(&v, &y)?, &p), &p), cur)))
    })())
}
fn grow(q: &mut Q) -> Out {
    let deposit_words = q.has(&["save", "saving", "savings", "deposit", "depositing", "contribute", "contributing", "add", "adding", "set aside", "put away", "investing", "invest"]);
    if !(q.has(&["compound interest", "compounded", "compounding", "compound", "invest", "invested", "investment", "investing", "grow", "grows", "future value", "worth", "interest", "savings account", "become"]) || deposit_words || q.has(&["apy"]) && q.nums().len() >= 3) || q.has(&["present value", "inflation", "double", "loan", "mortgage"]) {
        return None;
    }
    let only_interest = q.has(&["how much interest", "interest earned"]);
    let named = q.has(&["compound interest", "interest on"]);
    let cur = q.cur;
    let c = compounding(q);
    let start_first = q.takes(&["at the beginning of each month", "at the start of each month"]);
    let monthly = per_month(q);
    let yearly = if monthly.is_none() && deposit_words { q.before(&["a year", "per year", "each year", "every year", "annually"]) } else { None };
    let rt = rate(q)?;
    let y = years(q)?;
    let p = q.amount();
    if p.is_none() && monthly.is_none() && yearly.is_none() {
        return None;
    }
    q.claim("savings with interest");
    q.allow(&["compound", "compounded", "compounding", "invest", "invested", "investment", "investing", "grow", "grows", "future", "value", "worth", "interest", "savings", "account", "save", "saving", "deposit", "depositing", "contribute", "contributing", "add", "adding", "set", "aside", "put", "away", "after", "over", "and", "then", "balance", "bank", "starting", "initial", "earned", "earning", "earn", "become", "be", "into", "money", "month", "plus", "year", "principal", "return", "returns", "annual", "initially", "growing", "to", "end", "amount", "final", "years", "fund"]);
    Some((|| {
        rate_ok(&rt)?;
        let p = p.unwrap_or_else(|| r(0));
        if y > r(200) {
            return Err("I stop at 200 years, because no rate lasts that long".into());
        }
        let nominal = if rt.monthly { &rt.v * r(12) } else { rt.v.clone() };
        let c2 = if rt.monthly { Compounding::Times(12) } else if rt.effective { Compounding::Times(1) } else { c.unwrap_or(Compounding::Times(if monthly.is_some() { 12 } else { 1 })) };
        let rate_text = format!("{} a year, {}", pct(&nominal), match c2 { _ if rt.effective => "effective".to_string(), c => format!("compounded {}", c.name()) });
        if let Some(d) = monthly.as_ref().or(yearly.as_ref()) {
            let step = if monthly.is_some() { fr(1, 12) } else { r(1) };
            let n = &y / &step;
            let k = n.to_i64().filter(|n| *n > 0).ok_or("I need a whole number of deposits")?;
            let i = minus(&c2.over(&nominal, &step)?, &r(1));
            let f = |b: bool| ends(&i, |i| savings(&p, d, i, &n, b));
            let v = f(start_first)?;
            let put = &p + d * r(k);
            let every = if monthly.is_some() { "month" } else { "year" };
            let mut a = cash(ans("Regular saving", format!("{}{} saved each {every} for {} at {rate_text}", if p.is_zero() { String::new() } else { format!("{} to start and ", money(&p, cur)) }, money(d, cur), span_text(&y))), &v, cur);
            a = a.step(format!("Interest per {every} (i)"), if i.is_exact() { near(&i.lo) } else { i.dec(8) }).step("Deposits grow to d × ((1 + i)^n - 1) / i", format!("with d = {} and n = {k}", show(d))).step("You put in", money(&put, cur)).step("Interest earned", both(&minus(&v, &put), cur));
            a = a.note(if start_first { format!("Each deposit is made at the start of the {every}") } else { format!("Each deposit is made at the end of the {every}") });
            if !start_first {
                a = a.alt(format!("With each deposit at the start of the {every}"), both(&f(true)?, cur));
            }
            if c.is_none() && monthly.is_some() && !rt.monthly && !rt.effective {
                a = a.note("How often interest is added was not given, so monthly was used");
            }
            return Ok(a.assume("the rate stays the same throughout; taxes and fees are not included"));
        }
        let g = c2.over(&nominal, &y)?;
        let mut v = times(&g, &p);
        if g.form.starts_with("E^") {
            v.form = format!("{p}*{}", g.form);
        }
        let gain = minus(&v, &p);
        let mut a = cash(ans("Compound interest", format!("{} at {rate_text}, for {}", money(&p, cur), span_text(&y))), if only_interest { &gain } else { &v }, cur);
        a = match c2 {
            Compounding::Times(m) => a.step("Amount = P × (1 + r/m)^(m × years)", format!("{} × (1 + {}/{m})^{}", show(&p), show(&nominal), show(&(&y * r(m))))),
            Compounding::Continuous => a.step("Amount = P × e^(r × years)", format!("{} × e^{}", show(&p), show(&(&nominal * &y)))),
        };
        a = a.step(if only_interest { "Final amount" } else { "Interest earned" }, both(if only_interest { &v } else { &gain }, cur));
        if named && !only_interest {
            a.result = format!("{} in all, of which {} is interest", both(&v, cur), both(&gain, cur));
        }
        if c.is_none() && !rt.monthly && !rt.effective {
            a = a.note("How often interest is added was not given, so once a year was used");
            for c in [Compounding::Times(12), Compounding::Times(365)] {
                let w = times(&c.over(&nominal, &y)?, &p);
                a = a.alt(format!("Compounded {}", c.name()), both(&if only_interest { minus(&w, &p) } else { w }, cur));
            }
        }
        if let Compounding::Times(m) = c2 {
            if !(&y * r(m)).is_int() {
                a = a.note("The length is not a whole number of interest periods; growth is taken to continue smoothly within a period");
            }
        }
        Ok(a.assume("the rate stays the same throughout"))
    })())
}
fn goal(q: &mut Q) -> Out {
    if !(q.has(&["save", "saving", "deposit", "invest", "put away", "set aside"]) && q.has(&["reach", "to have", "goal", "target", "to get", "save up", "how much per month", "how much a month", "how much each month", "how much should i save", "how much do i need to save", "how much must i save", "need to save", "how long to save", "how long will it take to save"])) {
        return None;
    }
    let cur = q.cur;
    let long = q.has(&["how long"]);
    // "How much must I invest to have 10000 in 5 years" is one sum paid now
    let once = q.has(&["invest", "deposit"]) && !long && !q.has(&["save", "saving", "month", "monthly"]);
    q.takes(&["one time", "once", "as a lump sum", "lump sum"]);
    let c = compounding(q);
    let start = q.after(&["starting with", "start with", "already have", "i have", "starting from"]);
    let other = if long { per_other(q) } else { None };
    let pay = if long && other.is_none() { per_month(q).or_else(|| q.after(&["saving", "putting away"])) } else { None };
    let rt = rate(q);
    let y = years(q);
    // "How long" with a length of time in it: one of them would be left out silently
    if long && y.is_some() {
        return Some(Err("How often is the amount saved? Write, for example, saving 50 a month".into()));
    }
    let goal = q.amount()?;
    q.claim("a savings goal");
    q.takes(&["a month", "per month", "each month", "every month", "monthly"]);
    q.allow(&["today", "now", "save", "saving", "deposit", "invest", "put", "away", "set", "aside", "reach", "goal", "target", "up", "month", "must", "long", "take", "and", "savings", "interest", "after", "into", "year", "over", "earning", "starting", "already", "need", "monthly", "want", "worth"]);
    Some((|| {
        let start = start.unwrap_or_else(|| r(0));
        if goal <= start {
            return Err("The goal must be more than what you start with".into());
        }
        let free = Rate { v: r(0), monthly: false, effective: false };
        let has_rate = rt.is_some();
        let rt = rt.unwrap_or(free);
        rate_ok(&rt)?;
        let (i, how) = month_rate(&rt, c)?;
        let rate_text = if has_rate { format!(" at {} a year", pct(&rt.v)) } else { " with no interest".into() };
        let begin = if start.is_zero() { String::new() } else { format!(", starting with {}", money(&start, cur)) };
        if let Some((d, name)) = other {
            if has_rate {
                return Err(format!("With interest I can only work with an amount saved every month, not every {name}"));
            }
            if d <= r(0) {
                return Err("The amount saved must be greater than 0".into());
            }
            let v = (&goal - &start) / &d;
            let n = { let f = Rat::from(v.floor()); if f == v { f } else { f + r(1) } };
            return Ok(ans("Time to reach a goal", format!("saving {} a {name} to reach {}{begin}", money(&d, cur), money(&goal, cur))).rat(&n).words(format!("{} {name}{}", show(&n), if n.is_one() { "" } else { "s" })).step("Divide what is missing by the amount", format!("{} / {} {}", show(&(&goal - &start)), show(&d), eq(&v))).step("Balance then", money(&(&start + &n * &d), cur)).note(format!("Counts whole {name}s, with the amount put aside at the end of each")));
        }
        if let Some(d) = pay {
            let i = i.as_rat().ok_or("For this I need interest added monthly")?;
            if d <= r(0) {
                return Err("The monthly amount must be greater than 0".into());
            }
            let (mut b, mut n) = (start.clone(), 0);
            while b < goal {
                b = round_to(&(&b * (r(1) + i) + &d), 6);
                n += 1;
                if n > 1200 {
                    return Err("That would take more than 100 years".into());
                }
            }
            return Ok(ans("Time to reach a goal", format!("saving {} a month to reach {}{rate_text}{begin}", money(&d, cur), money(&goal, cur))).rat(&r(n)).words(crate::text::Span { months: r(n), days: r(0), secs: r(0) }.words()).step("Balance then", money(&b, cur)).note("Counts whole monthly deposits, made at the end of each month"));
        }
        let y = y.ok_or("I need how long you have, for example in 3 years")?;
        if once {
            let c2 = c.unwrap_or(Compounding::Times(1));
            let need = minus(&times(&c2.over(&rt.v, &-&y)?, &goal), &start);
            if need.lo.is_neg() {
                return Ok(ans("Investing for a goal", format!("reaching {} in {}{rate_text}{begin}", money(&goal, cur), span_text(&y))).words("Nothing more is needed: the interest on what you have is enough"));
            }
            let a = cash(ans("Investing for a goal", format!("the single sum to invest now that reaches {} in {}{rate_text}, compounded {}{begin}", money(&goal, cur), span_text(&y), c2.name())), &need, cur);
            let a = a.step("Divide the goal by the growth over that time", format!("{} / {}", show(&goal), c2.over(&rt.v, &y)?.dec(8)));
            let n = whole_months(&y)?;
            let v = ends(&i, |i| deposit_for_goal(&goal, &start, i, n))?;
            return Ok(if v.lo.is_neg() { a } else { a.alt("If the same amount is paid in every month instead", format!("{} a month", both(&v, cur))) }.assume("the rate stays the same throughout"));
        }
        let n = whole_months(&y)?;
        let v = ends(&i, |i| deposit_for_goal(&goal, &start, i, n))?;
        if v.lo.is_neg() {
            return Ok(ans("Saving for a goal", format!("reaching {} in {}{rate_text}{begin}", money(&goal, cur), span_text(&y))).words("Nothing more is needed: the interest on what you have is enough"));
        }
        let mut a = cash(ans("Saving for a goal", format!("the monthly deposit that reaches {} in {}{rate_text}{begin}", money(&goal, cur), span_text(&y))), &v, cur).unit("a month");
        if has_rate {
            a = a.step("Interest per month (i)", how).step("Deposit = goal × i / ((1 + i)^n - 1)", format!("with n = {n}"));
        } else {
            a = a.step("Divide by the number of months", format!("{} / {n}", show(&(&goal - &start)))).note("No interest rate was given, so none was used");
        }
        Ok(a.step("You put in", both(&times(&v, &r(n)), cur)).note("Each deposit is made at the end of the month"))
    })())
}
fn present_value(q: &mut Q) -> Out {
    if !q.takes(&["present value", "worth today", "worth now", "discounted value", "todays value", "present worth", "pv"]) {
        return None;
    }
    q.claim("a present value");
    let cur = q.cur;
    let c = compounding(q);
    let rt = rate(q);
    let y = years(q);
    let f = q.amount();
    q.allow(&["discount", "discounted", "rate", "received", "paid", "after", "future", "and", "payment", "payable", "due", "year", "over", "sum"]);
    Some((|| {
        let (Some(f), Some(rt), Some(y)) = (f, rt, y) else { return Err("I need an amount, a rate with a percent sign and a length of time, for example present value of 10000 in 5 years at 6%".into()) };
        rate_ok(&rt)?;
        let c2 = c.unwrap_or(Compounding::Times(1));
        let v = times(&c2.over(&rt.v, &-&y)?, &f);
        Ok(cash(ans("Present value", format!("the value today of {} received in {}, at {} a year compounded {}", money(&f, cur), span_text(&y), pct(&rt.v), c2.name())), &v, cur).step("Divide by the growth over that time", format!("{} / (1 + i)^n", show(&f))).step("Check", format!("{} grows to {}", both(&v, cur), money(&f, cur))).assume("the money could otherwise earn this rate"))
    })())
}
fn apy(q: &mut Q) -> Out {
    if !q.has(&["apy", "effective annual rate", "effective rate", "ear", "aer", "effective interest rate", "effective annual yield"]) || q.nums().iter().any(|&i| !q.t[i].pct) || !q.nums().iter().any(|&i| q.t[i].pct) || (0..q.len()).any(|i| q.span_at(i).is_some() && q.is_num(i)) {
        return None;
    }
    q.claim("converting between APR and APY");
    let c = compounding(q);
    let v = q.percent()?;
    // Which one was given: the word right after the number, else the order "apr to apy"
    let (a, y) = (q.find("apr").or_else(|| q.find("nominal")), q.find("apy").or_else(|| q.find("effective")));
    let n = q.t.iter().position(|t| t.pct)?;
    let given_apy = q.raw(n + 1) == "apy" || (a.is_some() && y.is_some() && y < a && q.raw(n + 1) != "apr" && q.has(&["to apr", "to an apr", "into apr", "as apr", "as an apr"]));
    q.allow(&["apy", "apr", "effective", "annual", "rate", "ear", "aer", "interest", "nominal", "yield", "convert", "into", "and", "equivalent", "corresponding", "year", "a"]);
    Some((|| {
        if v.is_neg() || v > r(10) {
            return Err("I need a rate from 0% to 1000%".into());
        }
        let c2 = c.unwrap_or(Compounding::Times(12));
        let note = |a: LifeAnswer| if c.is_none() { a.note("How often interest is added was not given, so monthly was used") } else { a };
        let show_pct = |x: &Num| match x.as_rat() { Some(x) => pct(x), None => format!("{}%", times(x, &r(100)).dec(6)) };
        if given_apy {
            let m = match c2 { Compounding::Times(m) => m, _ => return Err("For continuous compounding, ask for the natural logarithm of 1 plus the APY".into()) };
            let g = yearly_growth(&(r(1) + &v), &r(m))?;
            let x = times(&g, &r(m));
            let mut a = ans("APY to APR", format!("the yearly rate that amounts to {} when compounded {}", pct(&v), c2.name())).number(&x);
            a.result = show_pct(&x);
            return Ok(note(a.step("APR = m × ((1 + APY)^(1/m) - 1)", format!("with m = {m}"))));
        }
        let x = effective(&v, c2)?;
        let mut a = ans("APR to APY", format!("what {} a year amounts to when compounded {}", pct(&v), c2.name())).number(&x);
        if a.exact.as_ref().is_some_and(|e| e.len() > 60) {
            a.exact = None;
        }
        a.result = show_pct(&x);
        a = match c2 { Compounding::Times(m) => a.step("APY = (1 + APR/m)^m - 1", format!("(1 + {}/{m})^{m} - 1", show(&v))), _ => a.step("APY = e^APR - 1", format!("e^{} - 1", show(&v))) };
        if c.is_none() {
            let d = effective(&v, Compounding::Times(365))?;
            a = a.alt("Compounded daily", show_pct(&d));
        }
        Ok(note(a.note("APR ignores interest on interest; APY includes it")))
    })())
}
fn cagr(q: &mut Q) -> Out {
    if !q.takes(&["cagr", "compound annual growth rate", "annual growth rate", "annualized return", "annualised return", "average annual return", "annual rate of return", "annual return", "yearly growth rate"]) {
        return None;
    }
    q.claim("a yearly growth rate");
    let cur = q.cur;
    let y = years(q);
    let (a, b) = (q.amount(), q.amount());
    q.allow(&["over", "and", "grew", "grows", "growing", "went", "goes", "investment", "value", "after", "return", "if", "became", "becomes", "rate"]);
    Some((|| {
        let (Some(a), Some(b), Some(y)) = (a, b, y) else { return Err("I need a starting value, an ending value and a length of time, for example CAGR from 1000 to 2000 in 5 years".into()) };
        if a <= r(0) || b <= r(0) || y <= r(0) {
            return Err("Growth rates need positive values and a positive length of time".into());
        }
        let g = yearly_growth(&(&b / &a), &y)?;
        let mut x = ans("Yearly growth rate", format!("steady yearly growth from {} to {} in {}", money(&a, cur), money(&b, cur), span_text(&y))).number(&g);
        x.result = match g.as_rat() { Some(v) => pct(v), None => format!("{}%", times(&g, &r(100)).dec(6)) };
        Ok(x.step("Total growth factor", format!("{} / {} {}", show(&b), show(&a), eq(&(&b / &a)))).step("Take the root for one year and subtract 1", format!("({})^(1/{}) - 1", show(&(&b / &a)), show(&y))))
    })())
}
fn roi(q: &mut Q) -> Out {
    if !q.takes(&["return on investment", "roi"]) {
        return None;
    }
    q.claim("return on investment");
    let cur = q.cur;
    let gain = q.after(&["profit", "gain", "earned", "made"]);
    let (a, b) = (q.amount(), if gain.is_none() { q.amount() } else { None });
    q.allow(&["invested", "invest", "cost", "and", "sold", "bought", "returned", "got", "back", "now", "worth", "spent", "earned", "profit", "after", "value", "gain", "made"]);
    let a = a?;
    let g = match (gain, b) { (Some(g), _) => g, (None, Some(b)) => b - &a, _ => return Some(Err("I need what was invested and what it became, for example ROI invested 1000 returned 1250".into())) };
    if a <= r(0) {
        return Some(Err("The amount invested must be greater than 0".into()));
    }
    let v = &g / &a;
    let mut x = ans("Return on investment", format!("a gain of {} on {}", money(&g, cur), money(&a, cur))).rat(&v);
    x.result = pct(&v);
    Some(Ok(x.step("Gain divided by the amount invested", format!("{} / {} {}", show(&g), show(&a), eq(&v))).note("This ignores how long it took; for a yearly rate, give the time and ask for the annual growth rate")))
}
fn doubling(q: &mut Q) -> Out {
    let k = if q.takes(&["double", "doubling time", "doubles", "doubled", "doubling"]) { 2 } else if q.takes(&["triple", "triples"]) { 3 } else { return None };
    let c = compounding(q);
    let rt = rate(q)?;
    q.claim("how long money takes to grow");
    q.allow(&["long", "money", "take", "takes", "investment", "invested", "until", "my", "time", "years", "savings", "grow", "growing", "growth", "population", "prices", "year"]);
    Some((|| {
        rate_ok(&rt)?;
        let f = r(k);
        if rt.monthly {
            let v = years_to_grow(&f, &rt.v)?;
            return Ok(ans("Time to grow", format!("the time to grow {k} times as large at {} a month", pct(&rt.v))).number(&v).words(format!("{} months", v.dec(5))));
        }
        let c2 = c.unwrap_or(Compounding::Times(1));
        let e = if rt.v.is_zero() { Num::exact(r(0)) } else { effective(&rt.v, c2)? };
        let v = match c2 {
            Compounding::Continuous => Num::real(&format!("Log[{k}]/({})", rt.v), &|p| quod_num::Ball::from_i64(k, p).ln()?.div(&quod_num::Ball::rat(&rt.v, p)))?,
            _ => match e.as_rat() {
                Some(e) => years_to_grow(&f, e)?,
                None => ends(&e, |e| years_to_grow(&f, e))?,
            },
        };
        let mut a = ans("Time to grow", format!("the time to grow {k} times as large at {} a year, compounded {}", pct(&rt.v), c2.name())).number(&v).words(format!("{} years", v.dec(5)));
        a = a.step(format!("Solve (1 + rate)^t = {k}"), format!("t = ln {k} / ln(1 + rate) = {}", v.dec(8)));
        if c2 == Compounding::Times(1) {
            if let Ok(n) = whole_up(&v) {
                a = a.note(format!("With interest added only at the end of each year, the amount first reaches {k} times the start after {}", count(n, "year")));
            }
        }
        if k == 2 {
            a = a.note(format!("The rule of 72 estimates {} years", crate::num::sig(&(r(72) / (&rt.v * r(100))), 3)));
        }
        Ok(a)
    })())
}
fn whole_up(v: &Num) -> Result<i64, String> {
    let (a, b) = (crate::num::ceil(&v.lo), crate::num::ceil(&v.hi));
    if a == b { a.to_i64().ok_or_else(String::new) } else { Err(String::new()) }
}
fn inflation(q: &mut Q) -> Out {
    if !q.takes(&["inflation"]) {
        return None;
    }
    q.claim("inflation");
    let cur = q.cur;
    let past = q.has(&["buying power", "purchasing power", "worth in todays money", "todays money", "lose", "loses", "real value"]);
    // "What will 100 dollars be worth in 20 years" asks what it still buys; "worth today" asks the opposite
    let past = past || q.has(&["worth"]) && !q.has(&["worth today", "worth now", "today", "now", "cost", "costs", "price", "item"]);
    let rt = rate(q);
    let y = years(q);
    let p = q.amount();
    q.allow(&["ago", "rate", "worth", "after", "buying", "purchasing", "power", "year", "years", "adjusted", "adjust", "cost", "costs", "price", "item", "and", "future", "value", "real", "money", "todays", "lose", "loses", "yearly", "today", "now", "over", "same", "thing", "average", "since", "later", "dollar", "dollars"]);
    if rt.is_none() {
        q.mark(0, q.len());
        return Some(Err("I carry no price history, so I need the inflation rate from you, for example 100 dollars in 10 years at 3% inflation".into()));
    }
    Some((|| {
        let (Some(rt), Some(y)) = (rt, y) else { return Err("I need a length of time, for example 10 years".into()) };
        let p = p.ok_or("I need an amount of money, for example 100 dollars")?;
        if rt.v <= r(-1) || rt.v > r(100) {
            return Err("That inflation rate is outside what I accept".into());
        }
        let g = growth(&rt.v, &y)?;
        let (up, down) = (times(&g, &p), times(&growth(&rt.v, &-&y)?, &p));
        let tell = |a, v: &Num| cash(a, v, cur);
        let a = if past {
            tell(ans("Buying power", format!("what {} will buy after {} of {} yearly inflation, in today's money", money(&p, cur), span_text(&y), pct(&rt.v))), &down).step("Divide by the growth in prices", format!("{} / {}", show(&p), g.dec(8))).alt(format!("What something costing {} now will cost then", money(&p, cur)), both(&up, cur))
        } else {
            tell(ans("Inflation", format!("what something costing {} now will cost after {} of {} yearly inflation", money(&p, cur), span_text(&y), pct(&rt.v))), &up).step("Multiply by the growth in prices", format!("{} × {}", show(&p), g.dec(8))).alt(format!("What {} will still buy then, in today's money", money(&p, cur)), both(&down, cur))
        };
        Ok(a.assume("prices rise by the same percentage every year"))
    })())
}
fn wage(q: &mut Q) -> Out {
    const HOUR: &[&str] = &["an hour", "per hour", "/ hour", "/ hr", "hourly", "/ h", "per hr", "a hour", "hour"];
    const YEAR: &[&str] = &["a year", "per year", "yearly", "annually", "annual", "/ year", "/ yr", "per annum", "salary", "year"];
    if !q.has(&["salary", "wage", "hourly", "annual", "annually", "yearly", "a year", "per year", "per hour", "an hour"]) || q.nums().iter().any(|&i| q.t[i].pct) {
        return None;
    }
    let cur = q.cur;
    let hours = q.before(&["hours a week", "hours per week", "hours / week", "hour week", "hours weekly", "hour weeks"]);
    let weeks = q.before(&["weeks a year", "weeks per year", "weeks"]);
    let n = q.nums();
    let [i] = n.as_slice() else { return None };
    let i = *i;
    let v = q.val(i);
    let hit = |q: &Q, ws: &[&str]| ws.iter().map(|w| q.at(i + 1, w)).max().unwrap_or(0);
    let from_hour = hit(q, HOUR);
    let from_year = hit(q, YEAR);
    let to_year = from_hour > 0;
    if from_hour == 0 && from_year == 0 {
        // "salary of 60000 as an hourly rate"
        if q.after(&["salary", "annual salary", "yearly salary"]).is_none() || !q.has(&["hourly", "per hour", "an hour"]) {
            return None;
        }
    } else {
        q.mark(i, 1 + from_hour.max(from_year));
        if !(if to_year { q.has(YEAR) || q.has(&["annual", "salary", "make", "earn"]) } else { q.has(HOUR) }) {
            return None;
        }
    }
    q.claim("converting pay");
    q.allow(&["hourly", "hour", "salary", "wage", "rate", "yearly", "annual", "annually", "year", "per", "make", "earn", "convert", "pay", "into", "full", "time", "making", "equivalent", "and", "/", "working", "income", "job", "a", "before", "taxes"]);
    let (h, w) = (hours.clone().unwrap_or_else(|| r(40)), weeks.clone().unwrap_or_else(|| r(52)));
    let t = &h * &w;
    if t <= r(0) || h > r(168) || w > r(53) {
        return Some(Err("A week has at most 168 hours, and a year at most 53 weeks".into()));
    }
    let x = if to_year { &v * &t } else { &v / &t };
    let mut a = ans("Pay", format!("{} {} for {} hours a week, {} weeks a year", money(&v, cur), if to_year { "an hour" } else { "a year" }, show(&h), show(&w))).cash(&x, cur).unit(if to_year { "a year" } else { "an hour" });
    a = a.step("Hours in a year", format!("{} × {} = {}", show(&h), show(&w), group(&show(&t)))).step(if to_year { "Multiply" } else { "Divide" }, format!("{} {} {} {}", show(&v), if to_year { "×" } else { "/" }, show(&t), eq(&x)));
    if to_year {
        a = a.note(format!("That is {} a month and {} a week, before tax", money(&(&x / r(12)), cur), money(&(&v * &h), cur)));
    }
    if hours.is_none() && weeks.is_none() {
        let t2 = r(1950);
        a = a.note("Hours were not given, so a full-time year of 40 hours × 52 weeks was used").alt("With 37.5 hours a week", format!("{} {}", money(&(if to_year { &v * &t2 } else { &v / &t2 }), cur), if to_year { "a year" } else { "an hour" }));
    }
    Some(Ok(a))
}
