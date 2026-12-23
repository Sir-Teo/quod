//! Names for common slips, looked up only after a step is proved wrong.
//!
//! Each slip is a "mal-rule" in the sense of Brown and Burton's work on systematic errors in
//! arithmetic (1978) and Sleeman's on algebra (1984): a rewriting rule people use by mistake.
//! A slip is named when applying its rule once to the previous line gives the new line.
use crate::decide::compare;
use crate::real::*;
use quod_check::{diff, prove_equal};
use quod_engine::{arith, integrate, numeric, simplify};
use quod_expr::Expr;
use quod_num::Rat;

/// A recognised slip. `note` says what happened; `hint` points to a way forward without
/// giving the corrected line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slip {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub hint: &'static str,
}
macro_rules! slips {
    ($($k:ident $id:literal $name:literal $note:literal $hint:literal)*) => {
        $(pub const $k: Slip = Slip { id: $id, name: $name, note: $note, hint: $hint };)*
        /// Every slip Quod can name.
        pub const ALL: &[Slip] = &[$($k),*];
    };
}
slips! {
    POWER_OF_SUM "power-of-sum" "Power of a sum" "It looks as if the power was given to each term separately. Almost everyone does this at some point." "Write the bracket out twice and multiply every term by every term."
    MIDDLE_TERM "middle-term" "Middle term" "The squares are fine, but the cross terms appear twice when you multiply out." "Draw a 2 by 2 grid of products and count how often the mixed product shows up."
    FIRST_LAST "first-and-last-only" "Two products missing" "It looks as if only the first terms and the last terms were multiplied." "Each term of the first bracket meets each term of the second. How many products is that?"
    ROOT_OF_SUM "root-of-sum" "Root of a sum" "It looks as if the root was taken of each term separately." "Try it with 9 + 16: compare the root of the sum with the sum of the roots."
    LOG_OF_SUM "log-of-sum" "Logarithm of a sum" "It looks as if the logarithm was given to each term of a sum. Logarithms split products, not sums." "Look up which operation inside a logarithm turns into addition outside."
    LOG_PRODUCT "log-of-product" "Logarithm rules mixed up" "The rule for the logarithm of a product or quotient got mixed up here." "A logarithm turns multiplying into adding and dividing into subtracting. Check which one you need."
    FUNCTION_OF_SUM "function-of-sum" "Function of a sum" "It looks as if the function was applied to each part separately, like multiplication. Functions such as sin, cos and e^x don't work that way." "Test your rule with simple numbers, then look for the addition formula."
    FUNCTION_MULTIPLE "function-of-multiple" "Number pulled out of a function" "It looks as if a number inside the function was moved in front of it." "Compare both versions at one easy value. Is there a double-angle or similar rule you can use?"
    ONE_OVER_SUM "one-over-sum" "Dividing by a sum" "It looks as if a fraction with a sum below was split into two fractions. Only sums on top split." "Try 1/(1 + 1) and see what splitting would give."
    SIGN_DISTRIBUTION "sign-distribution" "Minus sign in front of a bracket" "The minus sign reached the first term in the bracket but not the others." "Multiply every term in the bracket by the number in front, sign included."
    PARTIAL_DISTRIBUTION "partial-distribution" "Only one term multiplied" "The factor in front of the bracket reached the first term but not the others." "Draw an arrow from the factor to each term in the bracket."
    CANCEL_TERMS "cancel-terms" "Cancelling a term" "Something that is added was cancelled. Only factors of the whole top and the whole bottom can go." "Can you write the top as a product with that factor in front?"
    DIVIDE_ONE_TERM "divide-one-term" "Only one term divided" "The division reached one term of the sum but not the others." "Split the fraction into one fraction for each term on top."
    ADD_FRACTIONS "add-fractions" "Adding tops and bottoms" "It looks as if the tops and the bottoms were added separately." "Would 1/2 + 1/2 work with that rule? Look for a common denominator first."
    EXPONENT_PRODUCT "exponents-multiplied" "Exponents combined the wrong way" "The exponents were combined with the wrong operation." "Write the powers out as repeated multiplication and count the factors."
    ADD_POWERS "adding-powers" "Unlike terms combined" "Terms that aren't alike were combined into one." "Only terms with exactly the same letters and exponents can be added together."
    CROSS "cross-multiply" "Cross-multiplying" "The numerators and denominators were paired up the wrong way." "To clear a fraction, multiply both sides by its denominator. What is left on each side?"
    NEGATIVE_EXPONENT "negative-exponent" "Special exponent" "A negative, zero or fractional exponent was read as an ordinary multiplication or sign." "Follow the pattern 2^3, 2^2, 2^1, ... and see where it leads."
    PARTIAL_POWER "power-of-product" "Power missed a factor" "The power reached one factor in the bracket but not the others." "Write the bracket out as many times as the power says."
    SQUARED_NEGATIVE "squared-negative" "Square and minus sign" "The minus sign and the power were applied in the wrong order." "Is the minus sign inside the bracket that is being raised to the power?"
    COEFFICIENT_POWER "coefficient-in-power" "Power reached too far" "The power was applied to the number in front as well." "Without a bracket, the power belongs only to what it touches."
    ORDER "order-of-operations" "Order of operations" "It looks as if an addition or subtraction was done before a multiplication." "Which comes first, multiplying or adding?"
    SIGN_SLIP "sign-slip" "A sign changed" "One term has the wrong sign. The rest of the line is fine." "Compare the lines term by term and look only at the plus and minus signs."
    PRODUCT_RULE "product-rule" "Derivative of a product" "It looks as if the derivatives of the two factors were multiplied together." "The product rule has two terms. In each one, only one factor is differentiated."
    QUOTIENT_RULE "quotient-rule" "Derivative of a quotient" "It looks as if the quotient rule was changed along the way, or the top and bottom were differentiated separately." "Write down the quotient rule first. Check the order on top and the square below."
    CHAIN_RULE "chain-rule" "Inner derivative missing" "The outside was differentiated, but the derivative of the inside is missing." "What is inside the function or bracket, and what is its derivative?"
    POWER_RULE_EXP "power-rule-on-exponential" "Power rule on an exponential" "The power rule was used where the variable is in the exponent." "Is the variable in the base or in the exponent? The two cases have different rules."
    POWER_RULE "power-rule" "Power rule half done" "The power rule has two parts, and one of them seems to be missing." "The old exponent does two jobs. What are they?"
    CONSTANT_TERM "derivative-of-constant" "Derivative of a constant" "A constant was carried into the derivative." "How fast does a constant change?"
    TRIG_SIGN "trig-sign" "Sign in a trig rule" "The function is right, but the sign in the derivative or integral of sine or cosine is not." "Sketch the curve and check whether it goes up or down just after 0."
    INTEGRAL_POWER "integral-power-rule" "Power rule for integrals" "The power rule for integrals seems to be missing a step, or the derivative rule was used." "Differentiate your answer. What would you have to change to get back what you started with?"
    INTEGRAL_FACTOR "integral-factor" "Constant factor off" "Your answer has the right shape but a wrong constant factor." "Differentiate your answer and compare the number in front."
    INTEGRAL_PRODUCT "integral-of-product" "Integral of a product" "It looks as if the two factors were integrated separately and multiplied." "Try substitution or integration by parts, or multiply out first."
    POLE "integral-across-pole" "Integrating across a break" "The function has no value somewhere in the range and shoots off there, so subtracting the end values doesn't work." "Where is the bottom of the fraction zero? Look at each side of that point separately."
    DIVIDED_BY_ZERO "divided-by-variable" "Dividing by something that can be zero" "Dividing both sides by an expression removes the solutions where that expression is zero." "Bring everything to one side and factor instead of dividing."
    PLUS_MINUS "forgotten-plus-minus" "Two square roots" "A positive number has two square roots, and one of them is missing here." "Which other number has the same square?"
    INVENTED "squaring-adds-solutions" "Solution that doesn't fit" "Squaring or multiplying both sides can bring in values that don't solve the first equation." "Put each value into the original equation and keep only those that work."
    MOVED_SIGN "moved-without-sign" "Moving a term across" "A term went to the other side without changing its sign." "Do the same thing to both sides: what do you add or subtract to make that term disappear?"
    WRONG_INVERSE "wrong-inverse" "Undoing with the wrong operation" "The number in front of the variable was undone with the wrong operation." "The number multiplies the variable. Which operation undoes multiplying?"
    DIVIDE_ALL "divide-every-term" "Not every term divided" "Both sides were divided, but not every term." "Each term on both sides has to be divided."
    ZERO_PRODUCT "zero-product" "Product that isn't zero" "Setting each factor equal to the right side only works when the right side is 0." "Bring everything to one side first, then factor."
    SQUARE_TERMS "squared-term-by-term" "Squaring each term" "When both sides were squared, each term was squared separately." "Get the root alone on one side first, or square the whole side as a bracket."
    FLIP "inequality-direction" "Direction of the inequality" "Multiplying or dividing by a negative number turns the inequality around." "Test one number from your answer in the line before."
    FLIP_NEEDLESS "inequality-turned" "Inequality turned around" "The inequality sign changed direction, but this step doesn't call for it." "The sign turns only when you multiply or divide by a negative number, or swap the sides."
    ABS_CASE "absolute-value-case" "Second case missing" "An absolute value equation usually has two cases, and one is missing." "Which two numbers have that distance from zero?"
    MISSING_SOLUTION "missing-solution" "A solution is missing" "What you have is right, but it isn't everything." "How many solutions should this equation have? Check that each factor or case was used."
}

fn list(h: &str, v: Vec<Expr>) -> Expr {
    match v.len() {
        0 => Expr::from(if h == "Times" { 1 } else { 0 }),
        1 => v.into_iter().next().unwrap(),
        _ => Expr::call(h, v),
    }
}
fn sum(v: Vec<Expr>) -> Expr {
    list("Plus", v)
}
fn prod(v: Vec<Expr>) -> Expr {
    list("Times", v)
}
pub fn parts(e: &Expr, h: &str) -> Vec<Expr> {
    // flattened one level at a time, so 3*(x*y) has three factors
    match e.args_of(h) {
        Some(a) => a.iter().flat_map(|t| parts(t, h)).collect(),
        None => vec![e.clone()],
    }
}
fn power(b: &Expr, n: &Expr) -> Expr {
    call("Power", &[b, n])
}
fn num(n: i64) -> Expr {
    Expr::from(n)
}
fn recip(e: &Expr) -> Expr {
    pow(e, Rat::from(-1))
}
fn even(n: &Expr) -> bool {
    n.as_i64().is_some_and(|n| n % 2 == 0 && n != 0)
}
/// Leading sign of a term: (negative?, without the sign).
fn unsigned(t: &Expr) -> (bool, Expr) {
    if let Some(r) = t.as_rat() {
        return (r.is_neg(), Expr::rat(r.abs()));
    }
    let f = parts(t, "Times");
    let k = f.iter().filter(|x| x.as_rat().is_some_and(|r| r.is_neg())).count();
    if k % 2 == 1 { (true, prod(f.iter().map(|x| x.as_rat().map_or(x.clone(), |r| Expr::rat(r.abs()))).collect())) } else { (false, t.clone()) }
}
/// The root people write for a term under a square root: x^2 -> x, 9 -> 3.
fn half(t: &Expr) -> Expr {
    if let Some(r) = rational(&call("Sqrt", &[t])) {
        return Expr::rat(r);
    }
    if t.args_of("Times").is_some() {
        return prod(parts(t, "Times").iter().map(half).collect());
    }
    if let Some([b, n]) = t.args_of("Power") {
        if let Some(n) = n.as_rat() {
            return pow(b, n * Rat::frac(1, 2));
        }
    }
    call("Sqrt", &[t])
}
type Out = Vec<(Slip, Expr)>;

/// Results of one wrong rule applied at the top of `e`.
fn here(e: &Expr, out: &mut Out) {
    let mut p = |s: Slip, w: Expr| out.push((s, w));
    let (h, a) = (e.head_name().unwrap_or(""), e.args());
    match (h, a) {
        ("Power", [b, n]) => {
            let ts = parts(b, "Plus");
            if ts.len() > 1 {
                if n.is_int(-1) {
                    p(ONE_OVER_SUM, sum(ts.iter().map(recip).collect()));
                } else if n.as_rat().is_some_and(|r| r == Rat::frac(1, 2)) {
                    p(ROOT_OF_SUM, sum(ts.iter().map(half).collect()));
                } else {
                    p(POWER_OF_SUM, sum(ts.iter().map(|t| power(t, n)).collect()));
                    p(POWER_OF_SUM, sum(ts.iter().map(|t| { let (m, u) = unsigned(t); let q = power(&u, n); if m { neg(&q) } else { q } }).collect()));
                    if n.is_int(2) && ts.len() == 2 {
                        let sq = [power(&ts[0], n), power(&ts[1], n)];
                        p(MIDDLE_TERM, sum(vec![sq[0].clone(), times(&ts[0], &ts[1]), sq[1].clone()]));
                    }
                }
            }
            let fs = parts(b, "Times");
            if fs.len() > 1 {
                for k in 0..fs.len() {
                    p(PARTIAL_POWER, prod(fs.iter().enumerate().map(|(j, f)| if (j == k) == (k > 0) { power(f, n) } else { f.clone() }).collect()));
                    p(PARTIAL_POWER, prod(fs.iter().enumerate().map(|(j, f)| if j == k { f.clone() } else { power(f, n) }).collect()));
                }
            }
            if even(n) {
                let (m, u) = unsigned(b);
                if m {
                    p(SQUARED_NEGATIVE, neg(&power(&u, n)));
                }
            }
            if let Some([c, m]) = b.args_of("Power") {
                p(EXPONENT_PRODUCT, power(c, &sum(vec![m.clone(), n.clone()])));
                p(EXPONENT_PRODUCT, power(c, &power(m, n)));
            }
            if let Some(r) = n.as_rat() {
                if r.is_neg() && (!r.is_int() || ts.len() == 1) && !(b.is_number() && r == Rat::from(-1)) {
                    p(NEGATIVE_EXPONENT, neg(&pow(b, -r.clone())));
                }
                if r.is_zero() {
                    p(NEGATIVE_EXPONENT, num(0));
                    p(NEGATIVE_EXPONENT, b.clone());
                }
                if !r.is_neg() && !r.is_one() && !r.is_zero() && (r.is_int() || r == Rat::frac(1, 2)) {
                    p(if r.is_int() { EXPONENT_PRODUCT } else { NEGATIVE_EXPONENT }, times(n, b));
                }
            }
            if parts(n, "Plus").len() > 1 {
                p(FUNCTION_OF_SUM, sum(parts(n, "Plus").iter().map(|t| power(b, t)).collect()));
            }
        }
        ("Sqrt", [b]) => {
            let ts = parts(b, "Plus");
            if ts.len() > 1 {
                p(ROOT_OF_SUM, sum(ts.iter().map(|t| { let (m, u) = unsigned(t); if m { neg(&half(&u)) } else { half(t) } }).collect()));
            }
            p(NEGATIVE_EXPONENT, times(&Expr::frac(1, 2), b));
        }
        ("Log", [.., u]) => {
            let lg = |t: &Expr| Expr::call("Log", a[..a.len() - 1].iter().cloned().chain([t.clone()]).collect());
            let ts = parts(u, "Plus");
            if ts.len() > 1 {
                p(LOG_OF_SUM, sum(ts.iter().map(|t| { let (m, u) = unsigned(t); if m { neg(&lg(&u)) } else { lg(t) } }).collect()));
                p(LOG_OF_SUM, prod(ts.iter().map(lg).collect()));
            }
            let fs = parts(u, "Times");
            if fs.len() > 1 {
                p(LOG_PRODUCT, prod(fs.iter().map(|f| match f.args_of("Power") { Some([b, n]) if n.is_int(-1) => recip(&lg(b)), _ => lg(f) }).collect()));
                p(LOG_PRODUCT, times(&fs[0], &lg(&prod(fs[1..].to_vec()))));
            }
            if let Some([b, n]) = u.args_of("Power") {
                p(LOG_PRODUCT, power(&lg(b), n));
            }
        }
        ("Sin" | "Cos" | "Tan" | "Abs" | "Exp" | "Sec" | "Csc" | "Cot", [u]) => {
            let f = |t: &Expr| call(h, &[t]);
            let ts = parts(u, "Plus");
            if ts.len() > 1 {
                p(FUNCTION_OF_SUM, sum(ts.iter().map(|t| { let (m, v) = unsigned(t); if m { neg(&f(&v)) } else { f(t) } }).collect()));
                p(FUNCTION_OF_SUM, sum(ts.iter().map(f).collect()));
            }
            let fs = parts(u, "Times");
            if fs.len() > 1 && fs[0].is_number() {
                p(FUNCTION_MULTIPLE, times(&fs[0], &f(&prod(fs[1..].to_vec()))));
            }
        }
        ("Plus", _) => {
            let ts = parts(e, "Plus");
            // logs and fractions
            for i in 0..ts.len() {
                for j in 0..ts.len() {
                    if i == j || ts.len() > 6 {
                        continue;
                    }
                    let rest = |w: Expr| sum(ts.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, t)| t.clone()).chain([w]).collect());
                    let ((mi, u), (mj, v)) = (unsigned(&ts[i]), unsigned(&ts[j]));
                    if let (Some([p0 @ .., x]), Some([q0 @ .., y]), false) = (u.args_of("Log"), v.args_of("Log"), mi) {
                        if p0 == q0 {
                            let lg = |t: Expr| Expr::call("Log", p0.iter().cloned().chain([t]).collect());
                            if mj {
                                p(LOG_PRODUCT, rest(times(&u, &recip(&v))));
                                p(LOG_PRODUCT, rest(lg(minus(x, y))));
                            } else if i < j {
                                p(LOG_PRODUCT, rest(lg(sum(vec![x.clone(), y.clone()]))));
                                p(LOG_PRODUCT, rest(times(&u, &v)));
                            }
                        }
                    }
                    if i < j {
                        let ((n1, d1), (n2, d2)) = (simplify::numden(&arith::canon(&ts[i])), simplify::numden(&arith::canon(&ts[j])));
                        if !(d1.is_int(1) && d2.is_int(1)) {
                            p(ADD_FRACTIONS, rest(times(&sum(vec![n1, n2]), &recip(&sum(vec![d1, d2])))));
                        }
                        // unlike terms
                        let split = |t: &Expr| {
                            let f = parts(t, "Times");
                            let (c, m): (Vec<Expr>, Vec<Expr>) = f.into_iter().partition(|x| x.is_number());
                            (prod(c), prod(m))
                        };
                        let ((c1, m1), (c2, m2)) = (split(&ts[i]), split(&ts[j]));
                        let c = sum(vec![c1.clone(), c2.clone()]);
                        if !(m1.is_int(1) && m2.is_int(1)) {
                            for m in [&m1, &m2, &times(&m1, &m2)] {
                                p(ADD_POWERS, rest(times(&c, m)));
                            }
                            p(ADD_POWERS, rest(prod(vec![c1, c2, m1, m2])));
                        }
                    }
                    // 2 + 3*4 read as (2 + 3)*4
                    let f = parts(&ts[j], "Times");
                    if f.len() > 1 && i + 1 == j {
                        p(ORDER, rest(times(&sum(vec![ts[i].clone(), f[0].clone()]), &prod(f[1..].to_vec()))));
                    }
                }
            }
        }
        ("Times", _) => {
            let fs = parts(e, "Times");
            for k in 0..fs.len() {
                let others = || prod(fs.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| f.clone()).collect());
                let ts = parts(&fs[k], "Plus");
                if ts.len() > 1 {
                    let c = others();
                    let (m, u) = unsigned(&c);
                    let first = times(&c, &ts[0]);
                    if m {
                        p(SIGN_DISTRIBUTION, sum([first.clone()].into_iter().chain(ts[1..].iter().map(|t| times(&u, t))).collect()));
                    }
                    p(if c.is_int(-1) { SIGN_DISTRIBUTION } else if rational(&c).is_some_and(|r| r.num().is_one()) { DIVIDE_ONE_TERM } else { PARTIAL_DISTRIBUTION }, sum([first].into_iter().chain(ts[1..].iter().cloned()).collect()));
                    // (6x + 4)/2 -> 3x + 4, (x + 6)/x -> 6 or 1 + 6
                    let (cn, cd) = simplify::numden(&arith::canon(&c));
                    if !cd.is_int(1) {
                        for i in 0..ts.len() {
                            let rest: Vec<Expr> = ts.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, t)| t.clone()).collect();
                            let part = times(&ts[i], &recip(&cd));
                            let n0 = if cn.is_int(1) { None } else { Some(cn.clone()) };
                            let wrap = |w: Expr| n0.as_ref().map_or(w.clone(), |n| times(n, &w));
                            let var = !cd.is_number();
                            p(if var { CANCEL_TERMS } else { DIVIDE_ONE_TERM }, wrap(sum([part].into_iter().chain(rest.clone()).collect())));
                            p(CANCEL_TERMS, wrap(sum(rest)));
                        }
                        let ds = parts(&cd, "Plus");
                        if ds.len() > 1 {
                            for i in 0..ts.len() {
                                for j in 0..ds.len() {
                                    if ts[i] == ds[j] || prove_equal(&ts[i], &ds[j]) {
                                        let drop = |v: &[Expr], k: usize| sum(v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, t)| t.clone()).collect());
                                        p(CANCEL_TERMS, times(&drop(&ts, i), &recip(&drop(&ds, j))));
                                    }
                                }
                            }
                        }
                    }
                    if fs.len() == 2 && k == 0 {
                        let us = parts(&fs[1], "Plus");
                        if us.len() == 2 && ts.len() == 2 {
                            p(FIRST_LAST, sum(vec![times(&ts[0], &us[0]), times(&ts[1], &us[1])]));
                        }
                    }
                }
                // -x^2 read as (-x)^2, 2x^2 read as (2x)^2
                if let Some([b, n]) = fs[k].args_of("Power") {
                    if n.as_i64().is_some_and(|n| n > 1) {
                        for j in 0..fs.len() {
                            if j != k && fs[j].is_number() {
                                let rest: Vec<Expr> = fs.iter().enumerate().filter(|(i, _)| *i != j && *i != k).map(|(_, f)| f.clone()).collect();
                                let w = prod(rest.into_iter().chain([power(&times(&fs[j], b), n)]).collect());
                                p(if fs[j].is_int(-1) { SQUARED_NEGATIVE } else { COEFFICIENT_POWER }, w);
                            }
                        }
                    }
                }
                for j in k + 1..fs.len() {
                    let ((b, m), (c, n)) = (fs[k].base_exp(), fs[j].base_exp());
                    if b == c && !b.is_int(1) {
                        let rest = |w: Expr| prod(fs.iter().enumerate().filter(|(i, _)| *i != j && *i != k).map(|(_, f)| f.clone()).chain([w]).collect());
                        if let (Some(r), Some(q)) = (m.as_rat(), n.as_rat()) {
                            p(EXPONENT_PRODUCT, rest(pow(&b, &r * &q)));
                            if q.is_neg() {
                                p(EXPONENT_PRODUCT, rest(pow(&b, r / -q)));
                            }
                        } else {
                            p(EXPONENT_PRODUCT, rest(power(&b, &times(&m, &n))));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
/// One wrong rule applied anywhere in `e`.
fn wrongs(e: &Expr, out: &mut Out, depth: u32) {
    if depth > 6 || out.len() > 900 {
        return;
    }
    here(e, out);
    let a = e.args();
    if let Some(h) = e.head_name() {
        for (k, t) in a.iter().enumerate() {
            let mut inner = vec![];
            wrongs(t, &mut inner, depth + 1);
            for (s, w) in inner {
                let mut b = a.to_vec();
                b[k] = w;
                out.push((s, Expr::call(h, b)));
            }
        }
    }
}
/// Numbers used to discard candidates quickly before asking the checker.
fn same(a: &Expr, b: &Expr) -> bool {
    let mut vs = a.variables();
    for v in b.variables() {
        if !vs.contains(&v) {
            vs.push(v);
        }
    }
    let env: Vec<(Expr, numeric::C)> = vs.iter().enumerate().map(|(k, v)| (v.clone(), numeric::c(1.734 + 0.618 * k as f64, 0.0))).collect();
    if let (Some(p), Some(q)) = (numeric::eval(a, &env), numeric::eval(b, &env)) {
        if p.finite() && q.finite() && ((p.re - q.re).abs() > 1e-7 * (1.0 + p.re.abs()) || (p.im - q.im).abs() > 1e-7) {
            return false;
        }
    }
    prove_equal(a, b)
}
/// The slip that turns `a` into `b`.
pub fn identity(a: &Expr, b: &Expr) -> Option<Slip> {
    if a.leaves() > 80 || b.leaves() > 80 {
        return None;
    }
    let mut w = vec![];
    wrongs(a, &mut w, 0);
    let hits: Vec<Slip> = w.iter().filter(|(_, c)| same(c, b)).map(|(s, _)| *s).collect();
    // the order of operations can be blamed for almost anything
    if let Some(s) = hits.iter().find(|s| **s != ORDER).or(hits.first()) {
        return Some(*s);
    }
    // factoring and collecting run the same rules backwards
    let mut w = vec![];
    wrongs(b, &mut w, 0);
    if let Some((s, _)) = w.iter().find(|(_, c)| same(a, c)) {
        return Some(*s);
    }
    sign_slip(a, b)
}
fn sign_slip(a: &Expr, b: &Expr) -> Option<Slip> {
    let ts = parts(&simplify::expand(&arith::canon(b)), "Plus");
    if ts.len() < 2 || ts.len() > 8 {
        return None;
    }
    (0..ts.len()).find(|&k| {
        let v = ts.iter().enumerate().map(|(j, t)| if j == k { neg(t) } else { t.clone() }).collect();
        same(a, &sum(v))
    })?;
    Some(SIGN_SLIP)
}

/// Derivatives of `f` with one typical slip each.
fn bad_diff(f: &Expr, x: &Expr) -> Out {
    let mut out = vec![];
    let d = |e: &Expr| diff(e, x).unwrap_or(num(0));
    if !f.contains(x) {
        return if f.is_int(0) { vec![] } else { vec![(CONSTANT_TERM, f.clone()), (CONSTANT_TERM, num(1))] };
    }
    if f == x {
        return vec![(POWER_RULE, x.clone()), (POWER_RULE, num(0))];
    }
    let (h, a) = (f.head_name().unwrap_or(""), f.args());
    let chain = |outer: &Expr, u: &Expr, out: &mut Out| {
        if u != x {
            out.push((CHAIN_RULE, outer.clone()));
            for (s, w) in bad_diff(u, x) {
                out.push((s, times(outer, &w)));
            }
        }
    };
    match (h, a) {
        ("Plus", _) => {
            for k in 0..a.len() {
                for (s, w) in bad_diff(&a[k], x) {
                    out.push((s, sum(a.iter().enumerate().map(|(j, t)| if j == k { w.clone() } else { d(t) }).collect())));
                }
            }
        }
        ("Times", _) => {
            let fs = parts(f, "Times");
            let (c, v): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|t| !t.contains(x));
            let c = prod(c);
            if v.len() == 1 {
                out.extend(bad_diff(&v[0], x).into_iter().map(|(s, w)| (s, times(&c, &w))));
            } else if v.len() >= 2 {
                out.push((PRODUCT_RULE, times(&c, &prod(v.iter().map(d).collect()))));
                for k in 0..v.len() {
                    // only one of the two terms
                    out.push((PRODUCT_RULE, times(&c, &prod(v.iter().enumerate().map(|(j, t)| if j == k { d(t) } else { t.clone() }).collect()))));
                }
                let (n, m) = simplify::numden(&arith::canon(f));
                if m.contains(x) {
                    let (dn, dm) = (d(&n), d(&m));
                    let top = minus(&times(&dn, &m), &times(&n, &dm));
                    out.push((QUOTIENT_RULE, times(&dn, &recip(&dm))));
                    out.push((QUOTIENT_RULE, times(&neg(&top), &pow(&m, Rat::from(-2)))));
                    out.push((QUOTIENT_RULE, times(&top, &recip(&m))));
                    out.push((QUOTIENT_RULE, times(&sum(vec![times(&dn, &m), times(&n, &dm)]), &pow(&m, Rat::from(-2)))));
                }
                if v.len() == 2 {
                    for k in 0..2 {
                        for (s, w) in bad_diff(&v[k], x) {
                            out.push((s, times(&c, &sum(vec![times(&w, &v[1 - k]), times(&v[k], &d(&v[1 - k]))]))));
                        }
                    }
                }
            }
        }
        ("Power", [b, n]) if !n.contains(x) => {
            let m = arith::canon(&minus(n, &num(1)));
            chain(&times(n, &power(b, &m)), b, &mut out);
            let du = d(b);
            out.push((POWER_RULE, times(&power(b, &m), &du)));
            out.push((POWER_RULE, prod(vec![n.clone(), f.clone(), du.clone()])));
            out.push((POWER_RULE, prod(vec![n.clone(), power(b, &sum(vec![n.clone(), num(1)])), du])));
            if let Some([..]) = b.args_of("Plus") {
                out.push((CHAIN_RULE, power(&d(b), n)));
            }
        }
        ("Power", [b, u]) | ("Log", [b, u]) if h == "Power" => {
            let du = d(u);
            let lower = power(b, &minus(u, &num(1)));
            out.push((POWER_RULE_EXP, times(u, &lower)));
            out.push((POWER_RULE_EXP, prod(vec![u.clone(), lower, du.clone()])));
            if b.is_sym("E") {
                chain(f, u, &mut out);
            } else {
                out.push((POWER_RULE_EXP, times(f, &du)));
                chain(&times(f, &call("Log", &[b])), u, &mut out);
            }
        }
        ("Exp", [u]) => {
            out.push((POWER_RULE_EXP, times(u, &call("Exp", &[&minus(u, &num(1))]))));
            chain(f, u, &mut out);
        }
        ("Sqrt", [u]) => chain(&times(&Expr::frac(1, 2), &recip(f)), u, &mut out),
        ("Log", [u]) => chain(&recip(u), u, &mut out),
        (_, [u]) => {
            let t = Expr::sym("\u{1}t");
            if let Some(o) = diff(&call(h, &[&t]), &t) {
                let o = o.subst_raw(&t, u);
                chain(&o, u, &mut out);
                if matches!(h, "Sin" | "Cos") {
                    out.push((TRIG_SIGN, prod(vec![num(-1), o, d(u)])));
                }
                // sin(u) -> sin(u') is also a missing chain rule
                out.push((CHAIN_RULE, call(h, &[&d(u)])));
                out.push((CHAIN_RULE, o_at(h, &d(u))));
            }
        }
        _ => {}
    }
    out
}
fn o_at(h: &str, u: &Expr) -> Expr {
    let t = Expr::sym("\u{1}t");
    diff(&call(h, &[&t]), &t).map_or(num(0), |o| o.subst_raw(&t, u))
}
pub fn derivative(f: &Expr, x: &Expr, g: &Expr) -> Option<Slip> {
    if f.leaves() > 60 {
        return None;
    }
    if let Some((s, _)) = bad_diff(f, x).iter().find(|(_, c)| same(c, g)) {
        return Some(*s);
    }
    // the right derivative followed by an algebra slip
    identity(&diff(f, x)?, g).or_else(|| if same(f, g) { None } else { sign_slip(&diff(f, x)?, g) })
}
/// `big` was offered as an antiderivative of `f`.
pub fn integral(f: &Expr, x: &Expr, big: &Expr) -> Option<Slip> {
    if f.leaves() > 60 {
        return None;
    }
    let dg = diff(big, x)?;
    let fs = parts(f, "Times");
    let v: Vec<&Expr> = fs.iter().filter(|t| t.contains(x)).collect();
    let anti = |e: &Expr| integrate::integrate(&arith::canon(e), x).map(|r| r.0);
    if v.len() >= 2 {
        let w: Option<Vec<Expr>> = fs.iter().map(|t| if t.contains(x) { anti(t) } else { Some(t.clone()) }).collect();
        if w.and_then(|w| diff(&prod(w), x)).is_some_and(|c| same(&c, &dg)) {
            return Some(INTEGRAL_PRODUCT);
        }
    }
    let ts = parts(&simplify::expand(&arith::canon(f)), "Plus");
    let trig = f.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos")));
    // one term of the sum handled wrongly
    for k in 0..ts.len() {
        let rest = sum(ts.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, t)| t.clone()).collect());
        let left = minus(&dg, &rest); // what the k-th term contributed
        let (c, m): (Vec<Expr>, Vec<Expr>) = parts(&ts[k], "Times").into_iter().partition(|t| !t.contains(x));
        let (c, m) = (prod(c), prod(m));
        if trig && same(&left, &neg(&ts[k])) {
            return Some(TRIG_SIGN);
        }
        let (b, n) = m.base_exp();
        if b == *x || m.is_int(1) {
            let n = if m.is_int(1) { Rat::zero() } else { n.as_rat()? };
            let up = &n + &Rat::one();
            let mut cs = vec![times(&c, &pow(x, up.clone())), times(&c, &m)];
            if let Some(d) = diff(&ts[k], x) {
                cs.push(d);
            }
            if !n.is_zero() {
                cs.push(prod(vec![c.clone(), Expr::rat(n.recip()), pow(x, up.clone())]));
                cs.push(prod(vec![c, Expr::rat(up), pow(x, &n + &Rat::one())]));
            }
            if cs.iter().any(|w| diff(w, x).is_some_and(|w| same(&w, &left))) {
                return Some(INTEGRAL_POWER);
            }
        }
    }
    let k = simplify::together(&arith::canon(&times(&dg, &recip(f))));
    if k.variables().is_empty() && !k.is_int(1) {
        return Some(if trig && k.is_int(-1) { TRIG_SIGN } else { INTEGRAL_FACTOR });
    }
    identity(f, &dg).filter(|s| *s != ADD_POWERS && *s != ORDER)
}

/// Numerator and denominator, also when the fraction was spread over a sum: x/4 + 3/4.
fn over(e: &Expr) -> (Expr, Expr) {
    let e = arith::canon(e);
    let ds: Vec<Expr> = parts(&e, "Plus").iter().map(|t| {
        let d = simplify::numden(t).1;
        let k = parts(t, "Times").iter().find_map(|f| f.as_rat()).unwrap_or(Rat::from(1));
        if d.is_int(1) { Expr::rat(Rat::from(k.den().clone())) } else { d }
    }).collect();
    if !ds[0].is_int(1) && ds.iter().all(|d| *d == ds[0]) { (simplify::expand(&times(&e, &ds[0])), ds[0].clone()) } else { simplify::numden(&e) }
}
/// The slip that turns the statement `p` into `s`, both about `x`.
pub fn equation(p: &Form, s: &Form, x: &Expr, lost: &[Expr], gained: &[Expr]) -> Option<Slip> {
    let (Form::Atom(a, r, b), true) = (p, p.vars().len() == 1) else { return None };
    if a.leaves() + b.leaves() > 100 {
        return None;
    }
    // without real solutions any wrong turn would seem to match
    if s.vars() == [x.clone()] && compare(s, &Form::None, x).same() {
        return None;
    }
    let agrees = |c: &Form| compare(c, s, x).same();
    if *r != Rel::Eq {
        if let Form::Atom(c, q, d) = s {
            let turn = |q: Rel| match q {
                Rel::Lt => Rel::Gt,
                Rel::Le => Rel::Ge,
                Rel::Gt => Rel::Lt,
                Rel::Ge => Rel::Le,
                q => q,
            };
            if agrees_with(p, &Form::Atom(c.clone(), turn(*q), d.clone()), x) {
                // did the step involve a negative factor?
                let slope = |u: &Expr, v: &Expr| simplify::coeffs(&arith::canon(&minus(u, v)), x).filter(|c| c.len() == 2).and_then(|c| sign(&c[1]));
                return Some(if slope(a, b) == Some(-1) || slope(a, b).zip(slope(c, d)).is_some_and(|(m, n)| m * n < 0) { FLIP } else { FLIP_NEEDLESS });
            }
        }
    }
    let at = |e: &Expr, v: &Expr| sign(&e.subst_raw(x, v));
    if *r == Rel::Eq && gained.is_empty() && !lost.is_empty() {
        if a.any(&mut |t| t.head_name() == Some("Abs") && t.contains(x)) || b.any(&mut |t| t.head_name() == Some("Abs") && t.contains(x)) {
            return Some(ABS_CASE);
        }
        let square = |e: &Expr| e.args_of("Power").is_some_and(|q| even(&q[1]) && q[0].contains(x));
        if square(&unsigned(a).1) && !b.contains(x) || square(&unsigned(b).1) && !a.contains(x) || (square(a) && square(b)) {
            return Some(PLUS_MINUS);
        }
        if lost.iter().all(|v| at(a, v) == Some(0) && at(b, v) == Some(0)) {
            return Some(DIVIDED_BY_ZERO);
        }
        // a x^2 = c, c not zero, solved with one root
        if lost.len() == 1 && s.solved(x) && s.atoms().iter().any(|(u, _, v)| sign(&Expr::call("Plus", vec![(if *u == x { *v } else { *u }).clone(), lost[0].clone()])) == Some(0)) {
            return Some(PLUS_MINUS);
        }
        if s.solved(x) {
            return Some(MISSING_SOLUTION);
        }
    }
    if *r == Rel::Eq && lost.is_empty() && !gained.is_empty() {
        return Some(INVENTED);
    }
    // product = c with c not zero
    if *r == Rel::Eq {
        for (u, v) in [(a, b), (b, a)] {
            let fs: Vec<Expr> = parts(u, "Times").into_iter().filter(|t| t.contains(x)).collect();
            if fs.len() >= 2 && !v.contains(x) && sign(v) != Some(0) {
                for c in [v.clone(), num(0)] {
                    if agrees(&Form::or(fs.iter().map(|t| Form::eq(t, &c)).collect())) {
                        return Some(ZERO_PRODUCT);
                    }
                }
            }
        }
    }
    let rel = |l: &Expr, m: &Expr| Form::Atom(l.clone(), *r, m.clone());
    let ((n1, d1), (n2, d2)) = (over(a), over(b));
    if !(d1.is_int(1) && d2.is_int(1)) && *r == Rel::Eq && [rel(&times(&n1, &d1), &times(&n2, &d2)), rel(&times(&n1, &n2), &times(&d1, &d2))].iter().any(agrees) {
        return Some(CROSS);
    }
    for (u, v) in [(a, b), (b, a)] {
        let us = parts(u, "Plus");
        let vs = parts(v, "Plus");
        for (k, t) in us.iter().enumerate() {
            if us.len() > 1 {
                let rest = sum(us.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, t)| t.clone()).collect());
                if agrees(&rel(&rest, &sum(vec![v.clone(), t.clone()]))) || agrees(&rel(&sum(vec![v.clone(), t.clone()]), &rest)) {
                    // 5x + 10 - 3 = 22 turned into 5x + 13 = 22: nothing moved
                    let stayed = matches!(s, Form::Atom(c, _, d) if (same(c, v) && c.leaves() == v.leaves()) || (same(d, v) && d.leaves() == v.leaves()));
                    return Some(if stayed && us.len() > 2 { SIGN_SLIP } else { MOVED_SIGN });
                }
            }
            // k x = c undone wrongly, possibly after moving the other terms
            let (c, m): (Vec<Expr>, Vec<Expr>) = parts(t, "Times").into_iter().partition(|f| !f.contains(x));
            let c = prod(c);
            if m.is_empty() || c.is_int(1) {
                continue;
            }
            let m = prod(m);
            if us.len() == 1 && !v.contains(x) {
                for w in [minus(v, &c), times(v, &c), times(&c, &recip(v)), sum(vec![v.clone(), c.clone()]), neg(&times(v, &recip(&c)))] {
                    if agrees(&rel(&m, &w)) {
                        return Some(if w == neg(&times(v, &recip(&c))) { SIGN_SLIP } else { WRONG_INVERSE });
                    }
                }
            }
            if us.len() > 1 {
                let others: Vec<Expr> = us.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, t)| t.clone()).collect();
                let q = recip(&c);
                let one = sum([m.clone()].into_iter().chain(others.iter().cloned()).collect());
                for w in [times(v, &q), v.clone()] {
                    if agrees(&rel(&one, &w)) {
                        return Some(DIVIDE_ALL);
                    }
                }
                let all = sum([m].into_iter().chain(others.iter().map(|t| times(t, &q))).collect());
                if agrees(&rel(&all, v)) {
                    return Some(DIVIDE_ALL);
                }
                if vs.len() > 1 {
                    for i in 0..vs.len() {
                        let w = sum(vs.iter().enumerate().map(|(j, t)| if i == j { times(t, &q) } else { t.clone() }).collect());
                        if agrees(&rel(&all, &w)) {
                            return Some(DIVIDE_ALL);
                        }
                    }
                }
            }
        }
        let sq = |v: &[Expr]| sum(v.iter().map(|t| pow(t, Rat::from(2))).collect());
        if us.len() > 1 && agrees(&rel(&sq(&us), &if vs.len() > 1 { sq(&vs) } else { pow(v, Rat::from(2)) })) {
            return Some(SQUARE_TERMS);
        }
    }
    // an algebra slip on one side
    for (u, v) in [(a, b), (b, a)] {
        let mut w = vec![];
        wrongs(u, &mut w, 0);
        for (k, c) in w.into_iter().take(250) {
            let f = if u == a { rel(&c, v) } else { rel(v, &c) };
            if quick(&f, s, x) && agrees(&f) {
                return Some(k);
            }
        }
    }
    // the same slip on both sides
    let (mut w, mut v) = (vec![], vec![]);
    wrongs(a, &mut w, 0);
    wrongs(b, &mut v, 0);
    for (k, c) in w.iter().take(40) {
        for (_, d) in v.iter().take(40).filter(|t| t.0 == *k) {
            let f = rel(c, d);
            if quick(&f, s, x) && agrees(&f) {
                return Some(*k);
            }
        }
    }
    if let Form::Atom(c, q, d) = s {
        let ts = parts(&simplify::expand(&arith::canon(&minus(c, d))), "Plus");
        if (2..=6).contains(&ts.len()) && !s.solved(x) {
            for k in 0..ts.len() {
                let v = ts.iter().enumerate().map(|(j, t)| if j == k { neg(t) } else { t.clone() }).collect();
                if agrees_with(p, &Form::Atom(sum(v), *q, num(0)), x) {
                    return Some(SIGN_SLIP);
                }
            }
        }
        if s.solved(x) && *q == Rel::Eq && agrees_with(p, &Form::eq(&neg(c), d), x) {
            return Some(SIGN_SLIP);
        }
    }
    None
}
fn agrees_with(p: &Form, s: &Form, x: &Expr) -> bool {
    compare(p, s, x).same()
}
/// Cheap filter: does the candidate equation vanish at a solution of `s`?
fn quick(c: &Form, s: &Form, x: &Expr) -> bool {
    let (Form::Atom(a, _, b), Form::Atom(u, _, v)) = (c, s) else { return true };
    if u != x || v.contains(x) {
        return true;
    }
    let Some(v) = numeric::real(v) else { return true };
    numeric::at(&minus(a, b), x, v).is_some_and(|r| r.abs() < 1e-7 * (1.0 + v.abs()).powi(4))
}
