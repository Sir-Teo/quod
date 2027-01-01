//! The usual distributions: density, probabilities, average and spread, the value that a given part stays below, expected
//! values and random numbers.
//!
//! A distribution is a row of [`LAWS`]: formulas in the parameters `#1`, `#2` and the value `#3`. What a parameter has to
//! satisfy is stated with the answer where it is a name, and refused where it is a number that does not fit. An area that
//! brings a distribution or a function of the same name takes over, because the functions here step behind.
use crate::decimals::{elements, R};
use crate::pieces::choose;
use crate::numeric::{INVERSE_ERF, INVERSE_ERFC};
use quod_engine::numeric::real;
use quod_expr::{flag, sym, Expr, Sym};
use quod_kernel::{attr::*, Basis::Taught, Cx, Function, Kind, Out, Span, Stop};
use quod_num::Rat;

struct Law {
    name: &'static str,
    /// What the parameters are if none are given.
    standard: &'static [&'static str],
    /// Its parameters are the two ends of a list.
    ends: bool,
    /// What the parameters have to satisfy, and the sentence for those that do not.
    needs: &'static [(&'static str, &'static str)],
    /// The values are whole numbers.
    whole: bool,
    /// All values lie from here to there.
    from: &'static str,
    to: &'static str,
    /// The density, or the chance of one value, inside of that.
    density: &'static str,
    /// The chance of a value up to `#3`, inside of that. For whole numbers `#3` is whole.
    below: &'static str,
    /// The same above `#3`: 1 without it loses the digits of a small one.
    above: &'static str,
    /// Where the average and the variance exist, and what they are.
    mean: (&'static str, &'static str),
    variance: (&'static str, &'static str),
    /// The value that the part `#3` stays below, if there is a formula.
    quantile: &'static str,
}
const LAWS: &[Law] = &[
    Law {
        name: "NormalDistribution", standard: &["0", "1"], ends: false, needs: &[("#2>0", "The standard deviation of a normal distribution must be greater than 0")], whole: false, from: "-Infinity", to: "Infinity",
        density: "Exp[-(#3-#1)^2/(2 #2^2)]/(Sqrt[2 Pi] #2)", below: "Erfc[(#1-#3)/(Sqrt[2] #2)]/2", above: "Erfc[(#3-#1)/(Sqrt[2] #2)]/2",
        mean: ("", "#1"), variance: ("", "#2^2"), quantile: "#1-Sqrt[2] #2 InverseErfc[2 #3]",
    },
    Law {
        name: "UniformDistribution", standard: &["0", "1"], ends: true, needs: &[("#1<#2", "The lower end of a uniform distribution must be below the upper end")], whole: false, from: "#1", to: "#2",
        density: "1/(#2-#1)", below: "(#3-#1)/(#2-#1)", above: "(#2-#3)/(#2-#1)", mean: ("", "(#1+#2)/2"), variance: ("", "(#2-#1)^2/12"), quantile: "#1+(#2-#1) #3",
    },
    Law {
        name: "ExponentialDistribution", standard: &[], ends: false, needs: &[("#1>0", "The rate of an exponential distribution must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "#1 Exp[-#1 #3]", below: "1-Exp[-#1 #3]", above: "Exp[-#1 #3]", mean: ("", "1/#1"), variance: ("", "1/#1^2"), quantile: "-Log[1-#3]/#1",
    },
    Law {
        name: "GammaDistribution", standard: &[], ends: false, needs: &[("#1>0", "The shape of a gamma distribution must be greater than 0"), ("#2>0", "The scale of a gamma distribution must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "#3^(#1-1) Exp[-#3/#2]/(#2^#1 Gamma[#1])", below: "1-GammaRegularized[#1,#3/#2]", above: "GammaRegularized[#1,#3/#2]", mean: ("", "#1 #2"), variance: ("", "#1 #2^2"), quantile: "",
    },
    Law {
        name: "ChiSquareDistribution", standard: &[], ends: false, needs: &[("#1>0", "The degrees of freedom must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "#3^(#1/2-1) Exp[-#3/2]/(2^(#1/2) Gamma[#1/2])", below: "1-GammaRegularized[#1/2,#3/2]", above: "GammaRegularized[#1/2,#3/2]", mean: ("", "#1"), variance: ("", "2 #1"), quantile: "",
    },
    Law {
        name: "StudentTDistribution", standard: &[], ends: false, needs: &[("#1>0", "The degrees of freedom must be greater than 0")], whole: false, from: "-Infinity", to: "Infinity",
        density: "Gamma[(#1+1)/2]/(Sqrt[#1 Pi] Gamma[#1/2]) (1+#3^2/#1)^(-(#1+1)/2)", below: "", above: "", mean: ("#1>1", "0"), variance: ("#1>2", "#1/(#1-2)"), quantile: "",
    },
    Law {
        name: "BetaDistribution", standard: &[], ends: false, needs: &[("#1>0", "Both parameters of a beta distribution must be greater than 0"), ("#2>0", "Both parameters of a beta distribution must be greater than 0")], whole: false, from: "0", to: "1",
        density: "#3^(#1-1) (1-#3)^(#2-1)/Beta[#1,#2]", below: "BetaRegularized[#3,#1,#2]", above: "BetaRegularized[1-#3,#2,#1]", mean: ("", "#1/(#1+#2)"), variance: ("", "#1 #2/((#1+#2)^2 (#1+#2+1))"), quantile: "",
    },
    Law {
        name: "BinomialDistribution", standard: &[], ends: false, needs: &[("#1>=0&&Element[#1,Integers]", "The number of trials must be a whole number that is not negative"), ("0<=#2<=1", "A probability must lie between 0 and 1")], whole: true, from: "0", to: "#1",
        density: "Binomial[#1,#3] #2^#3 (1-#2)^(#1-#3)", below: "BetaRegularized[1-#2,#1-#3,#3+1]", above: "BetaRegularized[#2,#3+1,#1-#3]", mean: ("", "#1 #2"), variance: ("", "#1 #2 (1-#2)"), quantile: "",
    },
    Law {
        name: "BernoulliDistribution", standard: &[], ends: false, needs: &[("0<=#1<=1", "A probability must lie between 0 and 1")], whole: true, from: "0", to: "1",
        density: "#1 #3+(1-#1) (1-#3)", below: "1-#1", above: "#1", mean: ("", "#1"), variance: ("", "#1 (1-#1)"), quantile: "",
    },
    Law {
        name: "PoissonDistribution", standard: &[], ends: false, needs: &[("#1>0", "The average of a Poisson distribution must be greater than 0")], whole: true, from: "0", to: "Infinity",
        density: "Exp[-#1] #1^#3/#3!", below: "GammaRegularized[#3+1,#1]", above: "1-GammaRegularized[#3+1,#1]", mean: ("", "#1"), variance: ("", "#1"), quantile: "",
    },
    Law {
        name: "GeometricDistribution", standard: &[], ends: false, needs: &[("0<#1<=1", "The probability of a geometric distribution must be greater than 0 and at most 1")], whole: true, from: "0", to: "Infinity",
        density: "#1 (1-#1)^#3", below: "1-(1-#1)^(#3+1)", above: "(1-#1)^(#3+1)", mean: ("", "(1-#1)/#1"), variance: ("", "(1-#1)/#1^2"), quantile: "Max[0,Ceiling[Log[1-#3]/Log[1-#1]]-1]",
    },
    Law {
        name: "LogNormalDistribution", standard: &[], ends: false, needs: &[("#2>0", "The standard deviation of the logarithm must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "Exp[-(Log[#3]-#1)^2/(2 #2^2)]/(Sqrt[2 Pi] #2 #3)", below: "Erfc[(#1-Log[#3])/(Sqrt[2] #2)]/2", above: "Erfc[(Log[#3]-#1)/(Sqrt[2] #2)]/2", mean: ("", "Exp[#1+#2^2/2]"), variance: ("", "(Exp[#2^2]-1) Exp[2 #1+#2^2]"), quantile: "Exp[#1-Sqrt[2] #2 InverseErfc[2 #3]]",
    },
    Law {
        name: "WeibullDistribution", standard: &[], ends: false, needs: &[("#1>0", "The shape of a Weibull distribution must be greater than 0"), ("#2>0", "The scale of a Weibull distribution must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "#1/#2 (#3/#2)^(#1-1) Exp[-(#3/#2)^#1]", below: "1-Exp[-(#3/#2)^#1]", above: "Exp[-(#3/#2)^#1]", mean: ("", "#2 Gamma[1+1/#1]"), variance: ("", "#2^2 (Gamma[1+2/#1]-Gamma[1+1/#1]^2)"), quantile: "#2 (-Log[1-#3])^(1/#1)",
    },
    Law {
        name: "FRatioDistribution", standard: &[], ends: false, needs: &[("#1>0", "The degrees of freedom must be greater than 0"), ("#2>0", "The degrees of freedom must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "(#1/#2)^(#1/2) #3^(#1/2-1) (1+#1 #3/#2)^(-(#1+#2)/2)/Beta[#1/2,#2/2]", below: "BetaRegularized[#1 #3/(#1 #3+#2),#1/2,#2/2]", above: "BetaRegularized[#2/(#1 #3+#2),#2/2,#1/2]", mean: ("#2>2", "#2/(#2-2)"), variance: ("#2>4", "2 #2^2 (#1+#2-2)/(#1 (#2-2)^2 (#2-4))"), quantile: "",
    },
    Law {
        name: "CauchyDistribution", standard: &[], ends: false, needs: &[("#2>0", "The width of a Cauchy distribution must be greater than 0")], whole: false, from: "-Infinity", to: "Infinity",
        density: "1/(Pi #2 (1+((#3-#1)/#2)^2))", below: "1/2+ArcTan[(#3-#1)/#2]/Pi", above: "1/2-ArcTan[(#3-#1)/#2]/Pi", mean: ("1<0", "#1"), variance: ("1<0", "#1"), quantile: "#1+#2 Tan[Pi (#3-1/2)]",
    },
    Law {
        name: "LaplaceDistribution", standard: &[], ends: false, needs: &[("#2>0", "The width of a Laplace distribution must be greater than 0")], whole: false, from: "-Infinity", to: "Infinity",
        density: "Exp[-Abs[#3-#1]/#2]/(2 #2)", below: "Piecewise[{{Exp[(#3-#1)/#2]/2,#3<#1}},1-Exp[(#1-#3)/#2]/2]", above: "Piecewise[{{1-Exp[(#3-#1)/#2]/2,#3<#1}},Exp[(#1-#3)/#2]/2]", mean: ("", "#1"), variance: ("", "2 #2^2"), quantile: "Piecewise[{{#1+#2 Log[2 #3],#3<=1/2}},#1-#2 Log[2-2 #3]]",
    },
    Law {
        name: "LogisticDistribution", standard: &[], ends: false, needs: &[("#2>0", "The width of a logistic distribution must be greater than 0")], whole: false, from: "-Infinity", to: "Infinity",
        density: "Exp[-(#3-#1)/#2]/(#2 (1+Exp[-(#3-#1)/#2])^2)", below: "1/(1+Exp[-(#3-#1)/#2])", above: "1/(1+Exp[(#3-#1)/#2])", mean: ("", "#1"), variance: ("", "Pi^2 #2^2/3"), quantile: "#1+#2 Log[#3/(1-#3)]",
    },
    Law {
        name: "RayleighDistribution", standard: &[], ends: false, needs: &[("#1>0", "The parameter of a Rayleigh distribution must be greater than 0")], whole: false, from: "0", to: "Infinity",
        density: "#3/#1^2 Exp[-#3^2/(2 #1^2)]", below: "1-Exp[-#3^2/(2 #1^2)]", above: "Exp[-#3^2/(2 #1^2)]", mean: ("", "#1 Sqrt[Pi/2]"), variance: ("", "(2-Pi/2) #1^2"), quantile: "#1 Sqrt[-2 Log[1-#3]]",
    },
    Law {
        name: "ParetoDistribution", standard: &[], ends: false, needs: &[("#1>0", "The least value of a Pareto distribution must be greater than 0"), ("#2>0", "The exponent of a Pareto distribution must be greater than 0")], whole: false, from: "#1", to: "Infinity",
        density: "#2 #1^#2 #3^(-#2-1)", below: "1-(#1/#3)^#2", above: "(#1/#3)^#2", mean: ("#2>1", "#1 #2/(#2-1)"), variance: ("#2>2", "#1^2 #2/((#2-1)^2 (#2-2))"), quantile: "#1 (1-#3)^(-1/#2)",
    },
    Law {
        name: "NegativeBinomialDistribution", standard: &[], ends: false, needs: &[("#1>0&&Element[#1,Integers]", "The number of successes must be a whole number greater than 0"), ("0<#2<=1", "A probability must be greater than 0 and at most 1")], whole: true, from: "0", to: "Infinity",
        density: "Binomial[#3+#1-1,#1-1] #2^#1 (1-#2)^#3", below: "BetaRegularized[#2,#1,#3+1]", above: "BetaRegularized[1-#2,#3+1,#1]", mean: ("", "#1 (1-#2)/#2"), variance: ("", "#1 (1-#2)/#2^2"), quantile: "",
    },
    Law {
        name: "DiscreteUniformDistribution", standard: &[], ends: true, needs: &[("#1<=#2", "The lower end of a uniform distribution must not be above the upper end"), ("Element[#1,Integers]&&Element[#2,Integers]", "The ends of a discrete uniform distribution must be whole numbers")], whole: true, from: "#1", to: "#2",
        density: "1/(#2-#1+1)", below: "(#3-#1+1)/(#2-#1+1)", above: "(#2-#3)/(#2-#1+1)", mean: ("", "(#1+#2)/2"), variance: ("", "((#2-#1+1)^2-1)/12"), quantile: "Max[#1,#1-1+Ceiling[#3 (#2-#1+1)]]",
    },
];
/// A distribution with its parameters.
struct Dist {
    law: &'static Law,
    p: Vec<Expr>,
}
fn n(k: i64) -> Expr {
    Expr::from(k)
}
fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
fn plus(a: &Expr, b: Expr) -> Expr {
    Expr::fn2(sym::PLUS, a.clone(), b)
}
fn less(a: &Expr, b: &Expr) -> Expr {
    Expr::fn2(sym::LESS, a.clone(), b.clone())
}
fn rough(e: &Expr) -> bool {
    e.flags() & flag::INEXACT != 0
}
impl Dist {
    /// The distribution that `e` names, after its parameters were looked at. `None`: it names none.
    fn read(cx: &mut Cx, e: &Expr) -> Result<Option<Dist>, Stop> {
        let Some(law) = e.head_name().and_then(|h| LAWS.iter().find(|l| l.name == h)).filter(|_| !e.is_atom()) else { return Ok(None) };
        let count = if law.ends || law.density.contains("#2") { 2 } else { 1 };
        let p = match e.args() {
            [] => law.standard.iter().map(|s| quod_expr::parse(s).unwrap()).collect(),
            [l] if law.ends => elements(l).unwrap_or_default(),
            a if !law.ends => a.to_vec(),
            _ => vec![],
        };
        if p.len() != count {
            if law.ends && matches!(e.args(), [l] if cx.is_open(l)) {
                return Ok(None);
            }
            return cx.refuse(Kind::Input, format!("{} needs {}", law.name, if law.ends { "a list with its two ends, such as {0, 1}" } else if count == 2 { "two parameters" } else { "one parameter" }));
        }
        let d = Dist { law, p };
        for (test, says) in law.needs {
            let test = cx.value(&d.put(test, None))?;
            for c in test.args_if(sym::AND).unwrap_or(std::slice::from_ref(&test)) {
                match cx.decide(c) {
                    Some(true) => {}
                    Some(false) => return cx.refuse(Kind::Input, *says),
                    None => cx.need(c.clone())?,
                }
            }
        }
        // Where nothing is left to chance, the formulas would ask for 0^0.
        let sure = |cx: &mut Cx, e: &Expr, k: i64| cx.decide(&Expr::fn2(sym::EQUAL, e.clone(), n(k))) == Some(true);
        let one = match law.name {
            "BinomialDistribution" if sure(cx, &d.p[1], 0) => Some(n(0)),
            "BinomialDistribution" if sure(cx, &d.p[1], 1) => Some(d.p[0].clone()),
            "GeometricDistribution" if sure(cx, &d.p[0], 1) => Some(n(0)),
            _ => None,
        };
        Ok(Some(match one {
            Some(k) => Dist { law: LAWS.iter().find(|l| l.name == "DiscreteUniformDistribution").unwrap(), p: vec![k.clone(), k] },
            None => d,
        }))
    }
    fn put(&self, s: &str, x: Option<&Expr>) -> Expr {
        let slot = |t: &Expr| match t.args_if(sym::SLOT)?.first()?.as_i64()? {
            3 => x.cloned(),
            k => self.p.get(usize::try_from(k - 1).ok()?).cloned(),
        };
        quod_expr::parse(s).expect("a formula of this file").rebuild_with(&slot, &mut |t| t)
    }
    fn end(&self, up: bool) -> Expr {
        self.put(if up { self.law.to } else { self.law.from }, None)
    }
    /// The formula for the chance of a value up to `x`, or above it, for an `x` between the ends.
    fn tail(&self, x: &Expr, up: bool) -> Expr {
        if self.law.name != "StudentTDistribution" {
            return self.put(if up { self.law.above } else { self.law.below }, Some(x));
        }
        // By the sign of `x`, the smaller side is a value of the beta function and the other one 1 without it.
        let small = self.put("BetaRegularized[#1/(#1+#3^2),#1/2,1/2]/2", Some(x));
        let large = plus(&n(1), times(vec![n(-1), small.clone()]));
        let (left, right) = if up { (large, small) } else { (small, large) };
        choose(Expr::fn2(sym::LESS_EQUAL, x.clone(), n(0)), left, right)
    }
}
/// The value of a formula in machine numbers: worked out exactly for the fractions that these numbers are, so that no digit
/// is lost in between, and then rounded.
fn rounded(cx: &mut Cx, d: &Dist, x: &Expr, f: &dyn Fn(&Dist, &Expr) -> Expr) -> Result<Expr, Stop> {
    let whole = |e: &Expr| e.rebuild_with(&|t| t.as_real().filter(|_| !t.is_list()).and_then(Rat::from_f64).map(Expr::rat), &mut |t| t);
    if !d.p.iter().any(rough) && !rough(x) || !d.p.iter().chain([x]).all(|e| e.bloom() == 0 || real(e).is_some()) {
        return Ok(f(d, x));
    }
    let v = cx.value(&f(&Dist { law: d.law, p: d.p.iter().map(whole).collect() }, &whole(x)))?;
    cx.machine();
    let v = cx.value(&Expr::fn2(sym::N, v, n(20)))?;
    cx.value(&Expr::fn1(sym::N, v))
}
fn is(cx: &mut Cx, a: &Expr, h: Sym, b: &Expr) -> Option<bool> {
    // Nothing is above infinity, and nothing below minus infinity.
    if b.is(sym::INFINITY) || a.args_if(sym::TIMES).is_some_and(|t| t.iter().any(|x| x.is(sym::INFINITY))) {
        return Some(!matches!(h, sym::GREATER | sym::GREATER_EQUAL | sym::EQUAL));
    }
    cx.decide(&Expr::fn2(h, a.clone(), b.clone()))
}
/// A distribution that is not in this file, or the state of a process at one time: `HypergeometricDistribution[4, 6, 15]`,
/// `WienerProcess[2, 3][5]`.
fn is_foreign(e: &Expr) -> bool {
    !e.is_list() && (e.head_name().is_some_and(|h| h.ends_with("Distribution") || h.ends_with("Process")) || e.len() == 1 && e.head().head_name().is_some_and(|h| h.ends_with("Process")))
}
/// The areas bring more distributions and more figures of them. Where there are no areas, nothing is asked.
pub(crate) fn elsewhere(cx: &Cx, name: &str, a: &[Expr]) -> Option<Out> {
    let h = Sym::new("DistributionMeasure");
    cx.is_built_in(h).then(|| Out::Eval(Expr::of(h, [vec![Expr::str(name)], a.to_vec()].concat())))
}
pub(crate) fn figure(cx: &Cx, name: &str, a: &[Expr]) -> R {
    Ok(if is_foreign(&a[0]) { elsewhere(cx, name, a) } else { None }.unwrap_or(Out::Same))
}
/// The middle half of a distribution, and the tables of MultinormalDistribution, which are in it already.
fn middle(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    if name == "InterquartileRange" && Dist::read(cx, &a[0])?.is_some() {
        let at = |k: i64| Expr::call("Quantile", vec![a[0].clone(), Expr::frac(k, 4)]);
        return Ok(Out::Eval(crate::tool::put("FullSimplify[uu - ll]", &[("uu", &at(3)), ("ll", &at(1))])));
    }
    if let ("Covariance" | "Correlation", Some([_, m])) = (name, a[0].args_of("MultinormalDistribution")) {
        if let Some(rows) = elements(m).and_then(|r| r.iter().map(elements).collect::<Option<Vec<_>>>()).filter(|r| r.iter().all(|x| x.len() == r.len())) {
            let over = |i: usize, j: usize| crate::tool::put("cc/Sqrt[vv ww]", &[("cc", &rows[i][j]), ("vv", &rows[i][i]), ("ww", &rows[j][j])]);
            return Ok(Out::Eval(if name == "Covariance" { m.clone() } else { Expr::list((0..rows.len()).map(|i| Expr::list((0..rows.len()).map(|j| over(i, j)).collect())).collect()) }));
        }
    }
    figure(cx, name, a)
}
fn undistributed(cx: &Cx, e: &Expr, name: &str) -> R {
    if cx.is_open(e) || e.head_sym().is_some_and(|h| !e.is_list() && h.name().ends_with("Distribution")) { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{name} needs a distribution, such as NormalDistribution[0, 1]")) }
}
/// The same for each element of a list, and as a function where no place is given.
fn spread(cx: &mut Cx, name: &str, a: &[Expr], f: fn(&mut Cx, &Dist, &Expr) -> R) -> R {
    let Some(d) = Dist::read(cx, &a[0])? else { return match figure(cx, name, a)? { Out::Same => undistributed(cx, &a[0], name), r => Ok(r) } };
    let Some(x) = a.get(1) else {
        return Ok(Out::Done(Expr::fn1(sym::FUNCTION, Expr::call(name, vec![a[0].clone(), Expr::fn1(sym::SLOT, n(1))]))));
    };
    if let Some(v) = elements(x) {
        cx.spend(8 * v.len() as u64)?;
        return Ok(Out::Eval(Expr::list(v.into_iter().map(|x| Expr::call(name, vec![a[0].clone(), x])).collect())));
    }
    Ok(match f(cx, &d, x)? {
        // A whole number was made of the value, and the answer to decimals is one in decimals.
        Out::Eval(v) if d.law.whole && x.flags() & flag::INEXACT != 0 => Out::Eval(Expr::fn1(sym::N, v)),
        r => r,
    })
}
fn density(cx: &mut Cx, d: &Dist, x: &Expr) -> R {
    let (lo, hi) = (d.end(false), d.end(true));
    if d.law.whole {
        let whole = Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::INTEGERS));
        match cx.decide(&whole) {
            Some(true) => {}
            Some(false) if x.as_real().is_some_and(|x| x.fract() == 0.0) => return density(cx, d, &Expr::call("Round", vec![x.clone()])),
            Some(false) => return Ok(Out::Done(n(0))),
            None => cx.need(whole)?,
        }
    }
    let inside = (is(cx, &lo, sym::LESS_EQUAL, x), is(cx, x, sym::LESS_EQUAL, &hi));
    let f = |d: &Dist, x: &Expr| d.put(d.law.density, Some(x));
    // At an end where the density has no value, the interval is taken without it.
    let open = !d.law.whole && matches!(d.law.name, "GammaDistribution" | "ChiSquareDistribution" | "BetaDistribution" | "LogNormalDistribution" | "WeibullDistribution" | "FRatioDistribution");
    if open && ([&lo, &hi].iter().any(|e| cx.decide(&Expr::fn2(sym::EQUAL, x.clone(), (*e).clone())) == Some(true))) {
        let v = cx.attempt(&f(d, x), 1_000_000)?;
        return match v {
            Ok(v) if real(&v).is_some() => Ok(Out::Eval(v)),
            _ => cx.refuse(Kind::Undefined, "The density grows beyond all bounds at this end, or has no value there"),
        };
    }
    Ok(match inside {
        (Some(false), _) | (_, Some(false)) => Out::Done(n(0)),
        (Some(true), Some(true)) => Out::Eval(rounded(cx, d, x, &f)?),
        (p, q) => {
            let h = if open { sym::LESS } else { sym::LESS_EQUAL };
            let when: Vec<Expr> = [(p, &lo, x), (q, x, &hi)].into_iter().filter(|c| c.0 != Some(true)).map(|(_, a, b)| if *b == *x { Expr::fn2(if open { sym::GREATER } else { sym::GREATER_EQUAL }, x.clone(), a.clone()) } else { Expr::fn2(h, a.clone(), b.clone()) }).collect();
            Out::Eval(cases(vec![(f(d, x), when)], n(0)))
        }
    })
}
fn cases(v: Vec<(Expr, Vec<Expr>)>, rest: Expr) -> Expr {
    let and = |c: Vec<Expr>| if c.len() == 1 { c[0].clone() } else { Expr::of(sym::AND, c) };
    Expr::fn2(sym::PIECEWISE, Expr::list(v.into_iter().map(|(v, c)| Expr::list(vec![v, and(c)])).collect()), rest)
}
/// The chance of a value up to `x`, or above it.
fn side(cx: &mut Cx, d: &Dist, x: &Expr, up: bool) -> R {
    let (lo, hi) = (d.end(false), d.end(true));
    let x = if d.law.whole { cx.value(&Expr::fn1(sym::FLOOR, x.clone()))? } else { x.clone() };
    let (none, all) = (n(up as i64), n(!up as i64));
    let (p, q) = (is(cx, &x, sym::LESS, &lo), is(cx, &x, sym::LESS, &hi));
    let f = |d: &Dist, x: &Expr| d.tail(x, up);
    if x.is(sym::INFINITY) || q == Some(false) {
        return Ok(Out::Done(all));
    }
    if p == Some(true) || x.args_if(sym::TIMES).is_some_and(|t| t.iter().any(|x| x.is(sym::INFINITY))) {
        return Ok(Out::Done(none));
    }
    if p == Some(false) && q == Some(true) {
        // A short sum is an exact fraction, and shows more than a value of the beta function.
        if let (true, Some(k), Some(m)) = (d.law.name == "BinomialDistribution", x.as_i64(), d.p[0].as_i64()) {
            if m <= 400 && !d.p.iter().any(rough) {
                cx.spend(50 * m as u64)?;
                let (a, b) = if up { (k + 1, m) } else { (0, k) };
                return Ok(Out::Eval(Expr::of(sym::PLUS, (a..=b).map(|j| d.put(d.law.density, Some(&n(j)))).collect())));
            }
        }
        if let (true, Some(k)) = (d.law.name == "PoissonDistribution" && !d.p.iter().any(rough), x.as_i64().filter(|k| *k <= 60)) {
            cx.spend(100 * k as u64)?;
            let sum = Expr::of(sym::PLUS, (0..=k).map(|j| times(vec![Expr::fn2(sym::POWER, d.p[0].clone(), n(j)), Expr::rat(Rat::new(1.into(), quod_num::Int::factorial(j as u64)))])).collect());
            let v = times(vec![Expr::fn1(sym::EXP, times(vec![n(-1), d.p[0].clone()])), sum]);
            return Ok(Out::Eval(if up { plus(&n(1), times(vec![n(-1), v])) } else { v }));
        }
        return Ok(Out::Eval(rounded(cx, d, &x, &f)?));
    }
    let mut v = vec![];
    if p.is_none() {
        v.push((none.clone(), vec![less(&x, &lo)]));
    }
    if q.is_none() {
        // The formula first, then what lies above.
        if p.is_none() {
            return Ok(Out::Eval(cases(vec![(none, vec![less(&x, &lo)]), (f(d, &x), vec![less(&x, &hi)])], all)));
        }
        return Ok(Out::Eval(cases(vec![(f(d, &x), vec![less(&x, &hi)])], all)));
    }
    Ok(Out::Eval(cases(v, f(d, &x))))
}
fn moment(cx: &mut Cx, a: &[Expr], pick: fn(&Law) -> (&'static str, &'static str), what: &str) -> R {
    let Some(d) = Dist::read(cx, &a[0])? else { return figure(cx, if what == "average" { "Mean" } else { "Variance" }, a) };
    let (when, v) = pick(d.law);
    if !when.is_empty() {
        let c = d.put(when, None);
        match cx.decide(&c) {
            Some(true) => {}
            Some(false) => return cx.refuse(Kind::Undefined, format!("This distribution has no {what}: the integral for it diverges")),
            None => cx.need(c)?,
        }
    }
    Ok(Out::Eval(d.put(v, None)))
}
fn deviation(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(d) = Dist::read(cx, &a[0])? else { return figure(cx, "StandardDeviation", a) };
    if d.law.name == "NormalDistribution" {
        return Ok(Out::Done(d.p[1].clone()));
    }
    Ok(Out::Eval(Expr::call("PowerExpand", vec![Expr::fn1(sym::SQRT, Expr::call("Variance", vec![a[0].clone()]))])))
}

// ---------- which value a given part stays below ----------
fn quantile(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(d) = Dist::read(cx, &a[0])? else { return figure(cx, "Quantile", a) };
    let q = &a[1];
    if let Some(v) = elements(q) {
        cx.spend(8 * v.len() as u64)?;
        return Ok(Out::Eval(Expr::list(v.into_iter().map(|x| Expr::call("Quantile", vec![a[0].clone(), x])).collect())));
    }
    match cx.decide(&Expr::of(sym::AND, vec![Expr::fn2(sym::LESS_EQUAL, n(0), q.clone()), Expr::fn2(sym::LESS_EQUAL, q.clone(), n(1))])) {
        Some(true) => {}
        Some(false) => return cx.refuse(Kind::Input, "The part of a distribution must lie between 0 and 1"),
        None => [Expr::fn2(sym::LESS, n(0), q.clone()), less(q, &n(1))].into_iter().try_for_each(|c| cx.need(c))?,
    }
    for (k, up) in [(0, false), (1, true)] {
        if cx.decide(&Expr::fn2(sym::EQUAL, q.clone(), n(k))) == Some(true) {
            return Ok(Out::Eval(d.end(up)));
        }
    }
    if d.law.name == "BernoulliDistribution" {
        return Ok(Out::Eval(choose(Expr::fn2(sym::LESS_EQUAL, q.clone(), plus(&n(1), times(vec![n(-1), d.p[0].clone()]))), n(0), n(1))));
    }
    if !d.law.quantile.is_empty() {
        return Ok(Out::Eval(rounded(cx, &d, q, &|d, q| d.put(d.law.quantile, Some(q)))?));
    }
    // The middle of what lies the same on both sides, and the two shapes that are an exponential in disguise.
    if d.law.name == "StudentTDistribution" && *q == Expr::frac(1, 2) {
        return Ok(Out::Done(n(0)));
    }
    if d.law.name == "ChiSquareDistribution" && d.p[0].is_int(2) {
        return Ok(Out::Eval(Expr::call("Quantile", vec![Expr::call("ExponentialDistribution", vec![Expr::frac(1, 2)]), q.clone()])));
    }
    if d.law.name == "GammaDistribution" && d.p[0].is_int(1) {
        return Ok(Out::Eval(Expr::call("Quantile", vec![Expr::call("ExponentialDistribution", vec![Expr::fn2(sym::POWER, d.p[1].clone(), n(-1))]), q.clone()])));
    }
    let numbers = d.p.iter().chain([q]).all(|e| real(e).is_some());
    if !numbers {
        return Ok(Out::Same);
    }
    if d.law.whole {
        return counted(cx, &d, q);
    }
    if !d.p.iter().chain([q]).any(rough) {
        return Ok(Out::Same);
    }
    searched(cx, &d, q)
}
/// The least whole number with at least the part `q` up to it. Each comparison is certain.
fn counted(cx: &mut Cx, d: &Dist, q: &Expr) -> R {
    let part = |cx: &mut Cx, k: i64| -> Result<bool, Stop> {
        let v = match side(cx, d, &n(k), false)? {
            Out::Eval(v) | Out::Done(v) => cx.value(&v)?,
            _ => return cx.refuse(Kind::Unsupported, "The parts of this distribution could not be compared"),
        };
        match cx.decide(&Expr::fn2(sym::GREATER_EQUAL, v, q.clone())) {
            Some(b) => Ok(b),
            None => cx.refuse(Kind::Unsupported, format!("It could not be decided whether the part up to {k} reaches {}", q.text(40).0)),
        }
    };
    let (mut lo, mut hi) = (-1i64, 1i64);
    while !part(cx, hi)? {
        cx.spend(100)?;
        lo = hi;
        hi = hi.saturating_mul(2);
        if hi > 1 << 50 {
            return cx.refuse(Kind::Budget, "The value is too large to be looked for");
        }
    }
    while hi - lo > 1 {
        let m = lo + (hi - lo) / 2;
        if part(cx, m)? { hi = m } else { lo = m }
    }
    if d.p.iter().chain([q]).any(rough) {
        cx.machine();
    }
    Ok(Out::Done(n(hi)))
}
/// The place where the part is `q`, by halving an interval with machine numbers, and the test that the exact function
/// passes `q` there.
fn searched(cx: &mut Cx, d: &Dist, q: &Expr) -> R {
    let exact = |e: &Expr| real(e).and_then(Rat::from_f64);
    let (Some(p), Some(r)) = (d.p.iter().map(exact).collect::<Option<Vec<Rat>>>(), exact(q)) else { return Ok(Out::Same) };
    let e = Dist { law: d.law, p: p.into_iter().map(Expr::rat).collect() };
    // The smaller side keeps its digits, in a form without a difference.
    let up = r > Rat::frac(1, 2);
    let want = if up { &Rat::one() - &r } else { r };
    let x = Expr::sym("\u{1}x");
    let side = |x: &Expr| match (e.law.name, up) {
        ("StudentTDistribution", _) => e.put("BetaRegularized[#1/(#1+#3^2),#1/2,1/2]/2", Some(x)),
        ("GammaDistribution", false) => e.put("(#3/#2)^#1 Exp[-#3/#2] Hypergeometric1F1[1,#1+1,#3/#2]/Gamma[#1+1]", Some(x)),
        ("ChiSquareDistribution", false) => e.put("(#3/2)^(#1/2) Exp[-#3/2] Hypergeometric1F1[1,#1/2+1,#3/2]/Gamma[#1/2+1]", Some(x)),
        _ => e.tail(x, up),
    };
    let Ok(f) = cx.compile(&[side(&x)], &[x]) else { return Ok(Out::Same) };
    let goal = want.to_f64();
    let part = |t: f64| f.run(&[t]).map(|v| v[0]).filter(|v| v.is_finite());
    let symmetric = e.law.name == "StudentTDistribution";
    // The part falls with `t` where it is the one above, and for the symmetric one on both sides of 0.
    let falls = up || symmetric;
    let bound = if e.law.name == "BetaDistribution" { 1.0 } else { f64::INFINITY };
    let (mut lo, mut hi) = (0.0f64, bound.min(1.0));
    let past = |t: f64| part(t).map(|v| (v < goal) == falls);
    while hi < bound && past(hi) == Some(false) {
        cx.spend(2000)?;
        (lo, hi) = (hi, hi * 4.0);
        if hi > 1e300 {
            return cx.refuse(Kind::Budget, "The value is too large to be looked for");
        }
    }
    // Small values are halved by their size and not by their distance.
    let mut low = hi;
    while lo == 0.0 {
        cx.spend(2000)?;
        low /= 16.0;
        if low < 1e-290 {
            return cx.refuse(Kind::Undefined, "This value is too close to 0 for machine numbers");
        }
        match past(low) {
            Some(false) => lo = low,
            Some(true) => hi = low,
            None => return cx.refuse(Kind::Unsupported, "The distribution could not be evaluated near this value"),
        }
    }
    for _ in 0..200 {
        cx.spend(2000)?;
        let m = lo + (hi - lo) / 2.0;
        if m <= lo || m >= hi {
            break;
        }
        if past(m) == Some(true) { hi = m } else { lo = m }
    }
    cx.machine();
    let mid = lo + (hi - lo) / 2.0;
    let certain = |cx: &mut Cx, t: f64| -> Result<Option<bool>, Stop> {
        let Some(t) = Rat::from_f64(t) else { return Ok(None) };
        Ok(cx.decide(&Expr::fn2(sym::LESS, side(&Expr::rat(t)), Expr::rat(want.clone()))))
    };
    let (a, b) = (certain(cx, mid * (1.0 - 1e-12))?, certain(cx, mid * (1.0 + 1e-12))?);
    if a.is_none() || b.is_none() || a == b {
        return cx.refuse(Kind::Unsupported, "The value could not be found to twelve digits");
    }
    Ok(Out::Done(Expr::real(if symmetric && !up { -mid } else { mid })))
}

// ---------- chances and expected values ----------
/// Several random numbers, one under a condition, or one of a distribution that is not in this file.
fn several(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Option<Out>, Stop> {
    let one = match a[1].args_of("Distributed") {
        Some([x, d]) if !x.is_list() && a[0].head_name() != Some("Conditioned") => { let d = cx.value(d)?; !is_foreign(&d) || Dist::read(cx, &d)?.is_some() }
        Some(_) => false,
        None => !(a[1].is_list() && !a[1].is_empty() && a[1].args().iter().all(|r| r.args_of("Distributed").is_some())),
    };
    Ok(if one { None } else { elsewhere(cx, name, a) })
}
/// `x \[Distributed] d`
fn drawn(cx: &mut Cx, e: &Expr, name: &str) -> Result<Option<(Expr, Expr)>, Stop> {
    if let Some([x, d]) = e.args_of("Distributed") {
        let v = cx.value(x)?;
        crate::calculus::unknown(cx, &v)?;
        if v.as_sym().is_some() {
            return Ok(Some((v, cx.value(d)?)));
        }
        return cx.refuse(Kind::Unsupported, format!("{name} works with one name and its distribution"));
    }
    cx.refuse(Kind::Input, format!("Write {name}[..., Distributed[x, NormalDistribution[0, 1]]]"))
}
/// `P(event)` as a formula in the function `CDF` and its relatives.
fn event(cx: &mut Cx, e: &Expr, x: &Expr, d: &Expr, whole: bool) -> Result<Option<Expr>, Stop> {
    cx.spend(100)?;
    let call = |f: &str, c: &Expr| Expr::call(f, vec![d.clone(), c.clone()]);
    if e.is(sym::TRUE) || e.is(sym::FALSE) {
        return Ok(Some(n(e.is(sym::TRUE) as i64)));
    }
    let minus = |a: Expr| times(vec![n(-1), a]);
    match (e.head_sym(), e.args()) {
        (Some(sym::NOT), [c]) => return Ok(event(cx, c, x, d, whole)?.map(|p| plus(&n(1), minus(p)))),
        (Some(sym::OR), [c, rest @ ..]) => {
            // P(A or B) = P(A) + P(B) - P(A and B)
            let rest = if rest.len() == 1 { rest[0].clone() } else { Expr::of(sym::OR, rest.to_vec()) };
            let both = cx.value(&Expr::fn2(sym::AND, c.clone(), rest.clone()))?;
            let v = [c.clone(), rest, both].iter().map(|c| event(cx, c, x, d, whole)).collect::<Result<Option<Vec<_>>, _>>()?;
            return Ok(v.map(|v| Expr::of(sym::PLUS, vec![v[0].clone(), v[1].clone(), minus(v[2].clone())])));
        }
        _ => {}
    }
    // Comparisons with numbers, all of which have to hold: the largest lower end and the smallest upper one.
    let mut all: Vec<(Sym, Expr)> = vec![];
    for c in e.args_if(sym::AND).unwrap_or(std::slice::from_ref(e)) {
        let Some(h) = c.head_sym().filter(|h| matches!(*h, sym::LESS | sym::LESS_EQUAL | sym::GREATER | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL)) else { return Ok(None) };
        for w in c.args().windows(2) {
            let turned = match h { sym::LESS => sym::GREATER, sym::LESS_EQUAL => sym::GREATER_EQUAL, sym::GREATER => sym::LESS, sym::GREATER_EQUAL => sym::LESS_EQUAL, h => h };
            match (w[0] == *x && !w[1].contains(x), w[1] == *x && !w[0].contains(x)) {
                (true, _) => all.push((h, w[1].clone())),
                (_, true) => all.push((turned, w[0].clone())),
                _ => return Ok(None),
            }
        }
    }
    if let [(h, c)] = &all[..] {
        let point = if whole { call("PDF", c) } else { n(0) };
        return Ok(Some(match *h {
            sym::LESS_EQUAL => call("CDF", c),
            sym::GREATER => call("SurvivalFunction", c),
            sym::EQUAL => point,
            sym::UNEQUAL => plus(&n(1), minus(point)),
            // Below a whole number is up to the one before it.
            sym::LESS if whole => call("CDF", &plus(&Expr::fn1(sym::CEILING, c.clone()), n(-1))),
            sym::GREATER_EQUAL if whole => call("SurvivalFunction", &plus(&Expr::fn1(sym::CEILING, c.clone()), n(-1))),
            sym::LESS => call("CDF", c),
            _ => call("SurvivalFunction", c),
        }));
    }
    if all.iter().any(|(h, _)| matches!(*h, sym::EQUAL | sym::UNEQUAL)) {
        return Ok(None);
    }
    // For whole numbers: above `lo` and up to `hi`.
    let (mut lo, mut hi) = (vec![], vec![]);
    for (h, c) in all {
        let before = plus(&Expr::fn1(sym::CEILING, c.clone()), n(-1));
        match h {
            sym::GREATER => lo.push(if whole { Expr::fn1(sym::FLOOR, c) } else { c }),
            sym::GREATER_EQUAL => lo.push(if whole { before } else { c }),
            sym::LESS_EQUAL => hi.push(if whole { Expr::fn1(sym::FLOOR, c) } else { c }),
            _ => hi.push(if whole { before } else { c }),
        }
    }
    let end = |cx: &mut Cx, v: Vec<Expr>, h: &str| cx.value(&Expr::call(h, v));
    if lo.is_empty() {
        let hi = end(cx, hi, "Min")?;
        return Ok(Some(call("CDF", &hi)));
    }
    let lo = end(cx, lo, "Max")?;
    if hi.is_empty() {
        return Ok(Some(call("SurvivalFunction", &lo)));
    }
    let hi = end(cx, hi, "Min")?;
    match cx.decide(&Expr::fn2(sym::LESS_EQUAL, lo.clone(), hi.clone())) {
        Some(true) => {}
        Some(false) => return Ok(Some(n(0))),
        None => cx.need(Expr::fn2(sym::LESS_EQUAL, lo.clone(), hi.clone()))?,
    }
    // Far above the middle both parts are nearly 1: there the ones above are taken away from each other.
    let middle = cx.value(&Expr::call("Mean", vec![d.clone()])).ok();
    let above = middle.is_some_and(|m| cx.decide(&Expr::fn2(sym::GREATER, lo.clone(), m)) == Some(true));
    Ok(Some(if above { plus(&call("SurvivalFunction", &lo), minus(call("SurvivalFunction", &hi))) } else { plus(&call("CDF", &hi), minus(call("CDF", &lo))) }))
}
fn probability(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(r) = several(cx, "Probability", a)? {
        return Ok(r);
    }
    let Some((x, d)) = drawn(cx, &a[1], "Probability")? else { return Ok(Out::Same) };
    let Some(law) = Dist::read(cx, &d)? else { return undistributed(cx, &d, "Probability") };
    let whole = law.law.whole;
    // EvenQ[x] is False for the name x, and says nothing about the numbers.
    let e = law.over(cx, &a[0], &x)?;
    let mut v = None;
    if let Some(e) = &e {
        if !e.contains(&x) && !e.is(sym::TRUE) && !e.is(sym::FALSE) {
            return Ok(Out::Same);
        }
        v = event(cx, e, &x, &d, whole)?;
    }
    if v.is_none() && whole {
        v = law.added(cx, &Expr::of(sym::IF, vec![a[0].clone(), n(1), n(0)]), &x)?;
    }
    if let (None, Some(e)) = (&v, e) {
        // Something like x^2 < 4 is written as intervals first.
        let r = cx.value(&Expr::call("Reduce", vec![e, x.clone(), Expr::symbol(sym::REALS)]))?;
        v = event(cx, &r, &x, &d, whole)?;
    }
    let Some(v) = v else { return cx.refuse(Kind::Unsupported, format!("This event could not be written as intervals of {}", x.text(20).0)) };
    // Machine numbers in the distribution: the parts are close to each other, and their difference is made exactly.
    let whole = v.rebuild_with(&|t| t.as_real().filter(|_| !t.is_list()).and_then(Rat::from_f64).map(Expr::rat), &mut |t| t);
    if !rough(&v) || whole.variables().iter().any(|y| real(y).is_none()) {
        return Ok(Out::Eval(v));
    }
    cx.machine();
    Ok(Out::Eval(Expr::fn1(sym::N, Expr::fn2(sym::N, whole, n(20)))))
}
/// E(x^k) for a whole k.
fn power_mean(cx: &mut Cx, d: &Dist, k: i64) -> Result<Option<Expr>, Stop> {
    if k == 0 {
        return Ok(Some(n(1)));
    }
    cx.spend(50 * (k * k) as u64)?;
    let (a, b) = (&d.p[0], d.p.get(1));
    // Also where x is 0.
    let pow = |x: &Expr, k: i64| if k == 0 { n(1) } else { Expr::fn2(sym::POWER, x.clone(), n(k)) };
    let rising = |x: &Expr, k: i64| times((0..k).map(|j| plus(x, n(j))).collect());
    Ok(Some(match d.law.name {
        "NormalDistribution" => {
            // E x^(j+1) = m E x^j + j s^2 E x^(j-1)
            let (mut p, mut q) = (n(1), a.clone());
            for j in 1..k {
                let next = cx.value(&Expr::fn1(sym::EXPAND, plus(&times(vec![a.clone(), q.clone()]), times(vec![n(j), pow(b.unwrap(), 2), p]))))?;
                (p, q) = (q, next);
            }
            q
        }
        "UniformDistribution" => {
            let b = b.unwrap();
            times(vec![Expr::frac(1, k + 1), Expr::of(sym::PLUS, (0..=k).map(|j| times(vec![pow(a, j), pow(b, k - j)])).collect())])
        }
        "ExponentialDistribution" => times(vec![Expr::int(quod_num::Int::factorial(k as u64)), pow(a, -k)]),
        "GammaDistribution" => times(vec![rising(a, k), pow(b.unwrap(), k)]),
        "ChiSquareDistribution" => times((0..k).map(|j| plus(a, n(2 * j))).collect()),
        "BetaDistribution" => times(vec![rising(a, k), pow(&rising(&plus(a, b.unwrap().clone()), k), -1)]),
        "StudentTDistribution" => {
            let c = Expr::fn2(sym::GREATER, a.clone(), n(k));
            match cx.decide(&c) {
                Some(true) => {}
                Some(false) => return cx.refuse(Kind::Undefined, format!("The expected value does not exist: the integral with the power {k} diverges")),
                None => cx.need(c)?,
            }
            if k % 2 == 1 {
                return Ok(Some(n(0)));
            }
            // v^(k/2) (1 3 5 ... (k-1)) / ((v-2)(v-4) ... (v-k))
            times((1..=k / 2).flat_map(|j| [a.clone(), n(2 * j - 1), pow(&plus(a, n(-2 * j)), -1)]).collect())
        }
        "BernoulliDistribution" => a.clone(),
        "LogNormalDistribution" => Expr::fn2(sym::POWER, Expr::symbol(sym::E), plus(&times(vec![n(k), a.clone()]), times(vec![Expr::frac(k * k, 2), pow(b.unwrap(), 2)]))),
        "WeibullDistribution" => times(vec![pow(b.unwrap(), k), Expr::call("Gamma", vec![plus(&n(1), times(vec![n(k), pow(a, -1)]))])]),
        "RayleighDistribution" => times(vec![pow(a, k), Expr::fn2(sym::POWER, n(2), Expr::frac(k, 2)), Expr::call("Gamma", vec![Expr::frac(k + 2, 2)])]),
        // Around the middle, which every power with an odd exponent leaves out
        "LaplaceDistribution" | "LogisticDistribution" => {
            let round = |j: i64| match (d.law.name, j) {
                (_, 0) => n(1),
                ("LaplaceDistribution", _) => Expr::int(quod_num::Int::factorial(j as u64)),
                _ => times(vec![pow(&Expr::symbol(sym::PI), j), plus(&pow(&n(2), j), n(-2)), Expr::fn1(sym::ABS, Expr::call("BernoulliB", vec![n(j)]))]),
            };
            Expr::of(sym::PLUS, (0..=k).step_by(2).map(|j| times(vec![Expr::call("Binomial", vec![n(k), n(j)]), pow(a, k - j), pow(b.unwrap(), j), round(j)])).collect())
        }
        "ParetoDistribution" | "FRatioDistribution" | "CauchyDistribution" => {
            // The tail falls like a power of x, and only smaller powers have an average
            let tail = match d.law.name { "ParetoDistribution" => b.unwrap().clone(), "FRatioDistribution" => times(vec![Expr::frac(1, 2), b.unwrap().clone()]), _ => n(1) };
            let c = Expr::fn2(sym::GREATER, tail.clone(), n(k));
            match cx.decide(&c) {
                Some(true) => {}
                Some(false) => return cx.refuse(Kind::Undefined, format!("The expected value does not exist: the integral with the power {k} diverges")),
                None => cx.need(c)?,
            }
            if d.law.name == "ParetoDistribution" {
                times(vec![tail.clone(), pow(a, k), pow(&plus(&tail, n(-k)), -1)])
            } else {
                times((0..k).flat_map(|j| [b.unwrap().clone(), pow(a, -1), plus(&times(vec![Expr::frac(1, 2), a.clone()]), n(j)), pow(&plus(&tail, n(-j - 1)), -1)]).collect())
            }
        }
        "DiscreteUniformDistribution" => return Ok(None),
        // By the powers x (x-1) (x-2) ..., whose averages are short, and Stirling's numbers.
        _ => {
            let mut s = vec![quod_num::Int::from(1)];
            for m in 1..=k as usize {
                let get = |j: usize| s.get(j).cloned().unwrap_or(quod_num::Int::from(0));
                s = (0..=m).map(|j| if j == 0 { quod_num::Int::from(0) } else { &get(j - 1) + &(&get(j) * &quod_num::Int::from(j as i64)) }).collect();
            }
            let falling = |j: i64| match d.law.name {
                "BinomialDistribution" => times([(0..j).map(|i| plus(a, n(-i))).collect(), vec![pow(b.unwrap(), j)]].concat()),
                "PoissonDistribution" => pow(a, j),
                "NegativeBinomialDistribution" => times(vec![rising(a, j), pow(&plus(&pow(b.unwrap(), -1), n(-1)), j)]),
                _ => times(vec![Expr::int(quod_num::Int::factorial(j as u64)), pow(&plus(&n(1), times(vec![n(-1), a.clone()])), j), pow(a, -j)]),
            };
            Expr::of(sym::PLUS, (1..=k).map(|j| times(vec![Expr::int(s[j as usize].clone()), falling(j)])).collect())
        }
    }))
}
fn expectation(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(r) = several(cx, "Expectation", a)? {
        return Ok(r);
    }
    let Some((x, e)) = drawn(cx, &a[1], "Expectation")? else { return Ok(Out::Same) };
    let Some(d) = Dist::read(cx, &e)? else { return undistributed(cx, &e, "Expectation") };
    let Some(f) = d.over(cx, &a[0], &x)? else {
        return Ok(d.added(cx, &a[0], &x)?.map_or(Out::Same, Out::Eval));
    };
    if !f.contains(&x) {
        return Ok(Out::Eval(f));
    }
    if d.p.iter().any(|p| p.contains(&x)) {
        return cx.refuse(Kind::Input, format!("{} is the random number and a parameter of its own distribution. Use another name", x.text(20).0));
    }
    if cx.value(&Expr::call("PolynomialQ", vec![f.clone(), x.clone()]))?.is(sym::TRUE) {
        let c = cx.value(&Expr::call("CoefficientList", vec![f.clone(), x.clone()]))?;
        let c = elements(&c).unwrap_or_default();
        if c.len() <= 60 {
            let mut sum = vec![];
            for (k, c) in c.iter().enumerate().filter(|c| !c.1.is_int(0)) {
                match power_mean(cx, &d, k as i64)? {
                    Some(m) => sum.push(times(vec![c.clone(), m])),
                    None => break,
                }
            }
            if sum.len() == c.iter().filter(|c| !c.is_int(0)).count() {
                return Ok(Out::Eval(Expr::fn1(sym::SIMPLIFY, Expr::of(sym::PLUS, sum))));
            }
        }
    }
    Ok(d.added(cx, &f, &x)?.map_or(Out::Same, Out::Eval))
}
impl Dist {
    /// What `f` says about every value `x` of this distribution at once, if that can be written.
    fn over(&self, cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
        let ends = (self.end(false), self.end(true));
        let given = crate::calculus::between(x, &ends.0, &ends.1);
        Ok(crate::calculus::one_formula(cx, f, x, &given, if self.law.whole { Span::Whole } else { Span::Interval })?.ok())
    }
    /// The sum or integral of `f` over all values `x`, each with its probability.
    fn added(&self, cx: &mut Cx, f: &Expr, x: &Expr) -> Result<Option<Expr>, Stop> {
        let term = times(vec![f.clone(), self.put(self.law.density, Some(x))]);
        let name = if self.law.whole { "Sum" } else { "Integrate" };
        let v = cx.value(&Expr::call(name, vec![term, Expr::list(vec![x.clone(), self.end(false), self.end(true)])]))?;
        Ok(Some(v).filter(|v| !v.any(&mut |t| t.head_name() == Some(name))))
    }
}

// ---------- random numbers ----------
/// Vigna's splitmix64. Its start is drawn from the session, so that `SeedRandom` repeats what follows.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Between 0 and 1, and neither of them.
    fn unit(&mut self) -> f64 {
        ((self.next() >> 12) as f64 + 0.5) / (1u64 << 52) as f64
    }
    /// Marsaglia's polar method.
    fn normal(&mut self) -> f64 {
        loop {
            let (u, v) = (2.0 * self.unit() - 1.0, 2.0 * self.unit() - 1.0);
            let s = u * u + v * v;
            if s < 1.0 && s > 0.0 {
                return u * (-2.0 * s.ln() / s).sqrt();
            }
        }
    }
    /// Marsaglia and Tsang, "A simple method for generating gamma variables", 2000.
    fn gamma(&mut self, a: f64) -> f64 {
        if a < 1.0 {
            return self.gamma(a + 1.0) * self.unit().powf(1.0 / a);
        }
        let d = a - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        loop {
            let x = self.normal();
            let v = (1.0 + c * x).powi(3);
            if v > 0.0 && self.unit().ln() < 0.5 * x * x + d - d * v + d * v.ln() {
                return d * v;
            }
        }
    }
}
/// The parts up to each whole number, from a first one on, for looking up which one a number between 0 and 1 falls to.
fn table(cx: &Cx, middle: f64, wide: f64, top: f64, ratio: impl Fn(f64) -> f64) -> Result<(f64, Vec<f64>), Stop> {
    let (from, to) = ((middle - 40.0 * wide - 60.0).floor().max(0.0), (middle + 40.0 * wide + 60.0).ceil().min(top));
    let count = to - from + 1.0;
    if !(count < 1e7) {
        return cx.refuse(Kind::Budget, "This distribution is too wide for random numbers here");
    }
    cx.spend(20 * count as u64)?;
    let _room = cx.reserve(16 * count as u64)?;
    // From the most likely one in both directions, each from the one beside it.
    let peak = (middle.floor().clamp(from, to) - from) as usize;
    let mut p = vec![0.0; count as usize];
    p[peak] = 1.0;
    for k in peak + 1..p.len() {
        p[k] = p[k - 1] * ratio(from + k as f64);
    }
    for k in (0..peak).rev() {
        p[k] = p[k + 1] / ratio(from + k as f64 + 1.0);
    }
    let sum: f64 = p.iter().sum();
    let mut s = 0.0;
    p.iter_mut().for_each(|x| {
        s += *x / sum;
        *x = s;
    });
    Ok((from, p))
}
fn variate(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(d) = Dist::read(cx, &a[0])? else { return match figure(cx, "RandomVariate", a)? { Out::Same => undistributed(cx, &a[0], "RandomVariate"), r => Ok(r) } };
    let shape: Vec<usize> = match a.get(1) {
        None => vec![],
        Some(s) => match elements(s).unwrap_or_else(|| vec![s.clone()]).iter().map(|k| k.as_i64().and_then(|k| usize::try_from(k).ok())).collect() {
            Some(v) => v,
            None => return cx.refuse(Kind::Input, "RandomVariate[d, n] needs a whole number of values"),
        },
    };
    let Some(p) = d.p.iter().map(|p| real(p).filter(|p| p.is_finite())).collect::<Option<Vec<f64>>>() else {
        return cx.refuse(Kind::Input, "Random numbers need a distribution whose parameters are numbers");
    };
    let count = shape.iter().try_fold(1usize, |c, k| c.checked_mul(*k)).filter(|c| *c <= 50_000_000);
    let Some(count) = count else { return cx.refuse(Kind::Budget, "These are too many random numbers") };
    cx.spend(60 * count as u64 + 100)?;
    let _room = cx.reserve(16 * count as u64)?;
    let seed = cx.value(&Expr::call("RandomInteger", vec![Expr::from((1i64 << 62) - 1)]))?;
    let mut dice = Dice(seed.as_i64().unwrap_or(0) as u64);
    let (x, y) = (p[0], p.get(1).copied().unwrap_or(0.0));
    let look = |t: &(f64, Vec<f64>), u: f64| t.0 + t.1.partition_point(|s| *s < u).min(t.1.len() - 1) as f64;
    let mut next: Box<dyn FnMut(&mut Dice) -> f64> = match d.law.name {
        "NormalDistribution" => Box::new(move |r| x + y * r.normal()),
        "UniformDistribution" => Box::new(move |r| {
            let u = r.unit();
            x * (1.0 - u) + y * u
        }),
        "ExponentialDistribution" => Box::new(move |r| -r.unit().ln() / x),
        "GammaDistribution" => Box::new(move |r| y * r.gamma(x)),
        "ChiSquareDistribution" => Box::new(move |r| 2.0 * r.gamma(x / 2.0)),
        "StudentTDistribution" => Box::new(move |r| r.normal() / (2.0 * r.gamma(x / 2.0) / x).sqrt()),
        "BetaDistribution" => Box::new(move |r| {
            let (g, h) = (r.gamma(x), r.gamma(y));
            g / (g + h)
        }),
        "BernoulliDistribution" => Box::new(move |r| (r.unit() < x) as i64 as f64),
        "DiscreteUniformDistribution" => Box::new(move |r| (x + (r.unit() * (y - x + 1.0)).floor()).min(y)),
        "GeometricDistribution" => Box::new(move |r| (r.unit().ln() / (-x).ln_1p()).floor()),
        "BinomialDistribution" => {
            let t = table(cx, x * y, (x * y * (1.0 - y)).sqrt(), x, |k| (x - k + 1.0) / k * (y / (1.0 - y)))?;
            Box::new(move |r| look(&t, r.unit()))
        }
        "LogNormalDistribution" => Box::new(move |r| (x + y * r.normal()).exp()),
        "CauchyDistribution" => Box::new(move |r| x + y * r.normal() / r.normal()),
        "FRatioDistribution" => Box::new(move |r| r.gamma(x / 2.0) / x / (r.gamma(y / 2.0) / y)),
        // From the formula for the quantile; 1 - u is as evenly spread as u
        "WeibullDistribution" => Box::new(move |r| y * (-r.unit().ln()).powf(1.0 / x)),
        "RayleighDistribution" => Box::new(move |r| x * (-2.0 * r.unit().ln()).sqrt()),
        "ParetoDistribution" => Box::new(move |r| x * r.unit().powf(-1.0 / y)),
        "LogisticDistribution" => Box::new(move |r| {
            let u = r.unit();
            x + y * (u / (1.0 - u)).ln()
        }),
        "LaplaceDistribution" => Box::new(move |r| x + y * (r.unit() / r.unit()).ln()),
        "NegativeBinomialDistribution" => {
            let t = table(cx, x * (1.0 - y) / y, (x * (1.0 - y)).sqrt() / y, f64::INFINITY, |k| (k + x - 1.0) / k * (1.0 - y))?;
            Box::new(move |r| look(&t, r.unit()))
        }
        _ => {
            let t = table(cx, x, x.sqrt(), f64::INFINITY, |k| x / k)?;
            Box::new(move |r| look(&t, r.unit()))
        }
    };
    let v: Vec<f64> = (0..count).map(|_| next(&mut dice)).collect();
    if v.iter().any(|v| !v.is_finite() || d.law.whole && v.abs() >= 9e15) {
        return cx.refuse(Kind::Undefined, "A random number of this distribution was too large for machine numbers");
    }
    cx.machine();
    if shape.is_empty() {
        return Ok(Out::Done(if d.law.whole { n(v[0] as i64) } else { Expr::real(v[0]) }));
    }
    let l = if d.law.whole { Expr::ints(v.into_iter().map(|v| v as i64).collect()) } else { Expr::reals(v) };
    Ok(if shape.len() == 1 { Out::Done(l) } else { Out::Eval(Expr::call("ArrayReshape", vec![l, Expr::ints(shape.into_iter().map(|k| k as i64).collect())])) })
}

// ---------- the inverse of the error function ----------
fn inverse(cx: &mut Cx, x: &Expr, name: &str, ends: [(i64, &str); 3]) -> R {
    for (k, v) in ends {
        if cx.decide(&Expr::fn2(sym::EQUAL, x.clone(), n(k))) == Some(true) {
            return Ok(Out::Eval(quod_expr::parse(v).unwrap()));
        }
    }
    if real(x).is_some_and(|v| v < ends[0].0.min(ends[2].0) as f64 || v > ends[0].0.max(ends[2].0) as f64) {
        return cx.refuse(Kind::Undefined, format!("{name} has real values between {} and {} only", ends[0].0.min(ends[2].0), ends[0].0.max(ends[2].0)));
    }
    Ok(Out::Same)
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
macro_rules! laws {
    ($($name:literal $lo:literal $hi:literal $usage:literal;)*) => {
        /// A distribution stands for itself, and other functions ask it questions.
        pub const LAWS_AS_FUNCTIONS: &[Function] = &[$(f($name, $usage, $lo, $hi)),*];
    };
}
laws! {
    "NormalDistribution" 0 2 "NormalDistribution[m, s] is the normal distribution with the average m and the standard deviation s; without arguments m = 0 and s = 1";
    "UniformDistribution" 0 1 "UniformDistribution[{a, b}] takes every number from a to b equally likely";
    "ExponentialDistribution" 1 1 "ExponentialDistribution[c] is the time until something happens that happens c times in one unit of time on average";
    "GammaDistribution" 2 2 "GammaDistribution[a, b] is the gamma distribution with shape a and scale b";
    "ChiSquareDistribution" 1 1 "ChiSquareDistribution[n] is the sum of the squares of n independent standard normal numbers";
    "StudentTDistribution" 1 1 "StudentTDistribution[n] is Student's distribution with n degrees of freedom";
    "BetaDistribution" 2 2 "BetaDistribution[a, b] is the beta distribution on the numbers from 0 to 1";
    "BinomialDistribution" 2 2 "BinomialDistribution[n, p] is the number of successes in n trials that succeed with probability p";
    "BernoulliDistribution" 1 1 "BernoulliDistribution[p] is 1 with probability p and otherwise 0";
    "PoissonDistribution" 1 1 "PoissonDistribution[m] is the number of events where m are expected and each comes independently";
    "GeometricDistribution" 1 1 "GeometricDistribution[p] is the number of failures before the first success, with probability p of success";
    "LogNormalDistribution" 2 2 "LogNormalDistribution[m, s] is the distribution of E^x where x is normal with the average m and the standard deviation s";
    "WeibullDistribution" 2 2 "WeibullDistribution[a, b] is the Weibull distribution of lifetimes with shape a and scale b";
    "FRatioDistribution" 2 2 "FRatioDistribution[n, m] is the F distribution with n degrees of freedom above and m below";
    "CauchyDistribution" 2 2 "CauchyDistribution[a, b] is the Cauchy distribution around a with half the width b at half the height";
    "LaplaceDistribution" 2 2 "LaplaceDistribution[m, b] falls off to both sides of m as E^(-Abs[x - m]/b)";
    "LogisticDistribution" 2 2 "LogisticDistribution[m, b] is the logistic distribution around m with the width b";
    "RayleighDistribution" 1 1 "RayleighDistribution[s] is the distance from the middle where both coordinates are normal with the standard deviation s";
    "ParetoDistribution" 2 2 "ParetoDistribution[k, a] has values from k on, and the part (k/x)^a of them lies above x";
    "NegativeBinomialDistribution" 2 2 "NegativeBinomialDistribution[n, p] is the number of failures before n successes, each with probability p";
    "DiscreteUniformDistribution" 1 1 "DiscreteUniformDistribution[{a, b}] takes every whole number from a to b equally likely";
}
pub const FUNCTIONS: &[Function] = &[
    f("PDF", "PDF[d, x] is the density of a distribution at x, or the probability of x for whole numbers", 1, 2).run(Taught, |cx, a| spread(cx, "PDF", a, density))
        .examples(&[("PDF[BinomialDistribution[3,1/2],2]", "3/8"), ("PDF[NormalDistribution[],0]", "1/Sqrt[2 Pi]")]),
    f("CDF", "CDF[d, x] is the probability of a value up to x", 1, 2).run(Taught, |cx, a| spread(cx, "CDF", a, |cx, d, x| side(cx, d, x, false)))
        .examples(&[("CDF[UniformDistribution[{0,4}],1]", "1/4"), ("CDF[NormalDistribution[],0]", "1/2")]),
    f("SurvivalFunction", "SurvivalFunction[d, x] is the probability of a value above x", 1, 2).run(Taught, |cx, a| spread(cx, "SurvivalFunction", a, |cx, d, x| side(cx, d, x, true)))
        .examples(&[("SurvivalFunction[ExponentialDistribution[2],3]", "E^(-6)")]),
    f("Mean", "Mean[d] is the average of a distribution", 1, 1).run(Taught, |cx, a| moment(cx, a, |l| l.mean, "average")).examples(&[("Mean[BinomialDistribution[10,1/5]]", "2")]),
    f("Variance", "Variance[d] is the average square of the distance from the average", 1, 1).run(Taught, |cx, a| moment(cx, a, |l| l.variance, "variance")).examples(&[("Variance[UniformDistribution[{0,6}]]", "3")]),
    f("StandardDeviation", "StandardDeviation[d] is the square root of the variance of a distribution", 1, 1).run(Taught, deviation).examples(&[("StandardDeviation[BinomialDistribution[100,1/2]]", "5")]),
    f("Median", "Median[d] is the value that half of a distribution stays below", 1, 1).run(Taught, |cx, a| if Dist::read(cx, &a[0])?.is_none() { figure(cx, "Median", a) } else { Ok(Out::Eval(Expr::call("Quantile", vec![a[0].clone(), Expr::frac(1, 2)]))) })
        .examples(&[("Median[ExponentialDistribution[1]]", "Log[2]")]),
    f("Quantile", "Quantile[d, q] is the least value x of a distribution whose CDF is at least q", 2, 2).run(Taught, quantile)
        .examples(&[("Quantile[ExponentialDistribution[1],1/2]", "Log[2]"), ("Quantile[BinomialDistribution[10,1/2],1/2]", "5")]),
    f("InverseCDF", "InverseCDF[d, q] is the same as Quantile[d, q]", 2, 2).run(Taught, |_, a| Ok(Out::Eval(Expr::call("Quantile", a.to_vec())))).examples(&[("InverseCDF[UniformDistribution[{0,8}],1/4]", "2")]),
    f("Distributed", "Distributed[x, d] says that x is a random number with the distribution d", 2, 2),
    f("Probability", "Probability[event, Distributed[x, d]] is how likely an event about x is", 2, 2).attrs(HOLD_ALL | CASES).binds(|a| a.get(1).and_then(|d| d.args().first().cloned()).into_iter().collect()).run(Taught, probability)
        .examples(&[("Probability[x>=2,Distributed[x,BinomialDistribution[3,1/2]]]", "1/2"), ("Probability[Abs[x]<1,Distributed[x,UniformDistribution[{-2,2}]]]", "1/2")]),
    f("Expectation", "Expectation[f, Distributed[x, d]] is the average of f over all x", 2, 2).attrs(HOLD_ALL | CASES).binds(|a| a.get(1).and_then(|d| d.args().first().cloned()).into_iter().collect()).run(Taught, expectation)
        .examples(&[("Expectation[x^2,Distributed[x,NormalDistribution[1,2]]]", "5"), ("Expectation[x (x-1),Distributed[x,PoissonDistribution[3]]]", "9")]),
    f("RandomVariate", "RandomVariate[d, n] is a list of n random numbers with the distribution d", 1, 2).run(Taught, variate)
        .examples(&[("Length[RandomVariate[NormalDistribution[0,1],5]]", "5"), ("RandomVariate[DiscreteUniformDistribution[{3,3}]]", "3")]),
    f("Moment", "Moment[d, k] is the average of x^k for a distribution", 2, 2).run(Taught, |cx, a| figure(cx, "Moment", a)).examples(&[("Moment[NormalDistribution[0,1],4]", "3")]),
    f("CentralMoment", "CentralMoment[d, k] is the average of (x - Mean[d])^k for a distribution", 2, 2).run(Taught, |cx, a| figure(cx, "CentralMoment", a)).examples(&[("CentralMoment[ExponentialDistribution[2],2]", "1/4")]),
    f("Skewness", "Skewness[d] says how far a distribution leans to one side", 1, 1).run(Taught, |cx, a| figure(cx, "Skewness", a)).examples(&[("Skewness[ExponentialDistribution[3]]", "2")]),
    f("Kurtosis", "Kurtosis[d] says how heavy the ends of a distribution are", 1, 1).run(Taught, |cx, a| figure(cx, "Kurtosis", a)).examples(&[("Kurtosis[NormalDistribution[0,1]]", "3")]),
    f("InterquartileRange", "InterquartileRange[d] is the distance from the first to the third quartile of a distribution", 1, 1).run(Taught, |cx, a| middle(cx, "InterquartileRange", a)).examples(&[("InterquartileRange[UniformDistribution[{0,8}]]", "4")]),
    f("Covariance", "Covariance[d] is the table of variances of a distribution of several numbers", 1, 1).run(Taught, |cx, a| middle(cx, "Covariance", a)).examples(&[("Covariance[MultinormalDistribution[{0,0},{{1,1},{1,4}}]]", "{{1,1},{1,4}}")]),
    f("Correlation", "Correlation[d] is the table of correlations of a distribution of several numbers", 1, 1).run(Taught, |cx, a| middle(cx, "Correlation", a)).examples(&[("Correlation[MultinormalDistribution[{0,0},{{1,1},{1,4}}]]", "{{1,1/2},{1/2,1}}")]),
    f("InverseErf", "InverseErf[x] is the number whose Erf is x", 1, 1).attrs(LISTABLE).numeric(&INVERSE_ERF).derivative(&["Sqrt[Pi]/2 Exp[InverseErf[#]^2]&"]).domain("-1 < # < 1 &").run(Taught, |cx, a| inverse(cx, &a[0], "InverseErf", [(-1, "-Infinity"), (0, "0"), (1, "Infinity")]))
        .examples(&[("InverseErf[0]", "0"), ("Round[1000 InverseErf[1/2]]", "477")]),
    f("InverseErfc", "InverseErfc[x] is the number whose Erfc is x", 1, 1).attrs(LISTABLE).numeric(&INVERSE_ERFC).derivative(&["-Sqrt[Pi]/2 Exp[InverseErfc[#]^2]&"]).domain("0 < # < 2 &").run(Taught, |cx, a| inverse(cx, &a[0], "InverseErfc", [(2, "-Infinity"), (1, "0"), (0, "Infinity")]))
        .examples(&[("InverseErfc[1]", "0"), ("Round[1000 InverseErfc[1/2]]", "477")]),
];
