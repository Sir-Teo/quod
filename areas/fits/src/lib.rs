//! Curves through data: lines and polynomials, twenty-five curves with a name, a formula of one's own, straight and smooth
//! joining. A fit is a value, `FittedModel`, with its errors, a picture and predictions with their range.
//!
//! Typical questions: line of best fit (1,2),(2,3),(3,5) | linear regression x 1 2 3 y 2 4 6 | exponential fit 1 2, 2 4, 3 8 |
//! fit y = a exp(-k t) to (0,5),(1,3),(2,2) | which curve fits (1,2),(2,5),(3,11) | interpolate between (1,10) and (3,20) at 2 |
//! predict y at x = 10 from (1,2),(2,3),(3,5) | half-life from (0,100),(5,60),(10,37)
//! Truth: exact least squares in fractions against NumPy; the others against SciPy 1.18.1; data of Bates and Watts
//! Traps: a fit shows no cause; a trend line of a spreadsheet fits logarithms, which is another question; outside of the points
//! everything is a guess; several best curves; as many letters as points
//! Later: smoothing, errors in x, curves given by a differential equation, weights from the data
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Machine, Sampled}, Cx, Entry, Out, R};
use quod_expr::Expr;
mod curves;
mod join;
mod model;
mod read;
mod search;

const SCIPY: &str = "compared with SciPy 1.18.1, curve_fit, and with Newton's way in 40 digits of mpmath 1.3";
const LEAST: &str = "Gauss, Theoria motus (1809); compared with NumPy, lstsq";
const PUROMYCIN: &str = "D. Bates and D. Watts, Nonlinear Regression Analysis and Its Applications (1988), the Puromycin data; compared with SciPy 1.18.1 and with mpmath 1.3 in 40 digits";
/// Words that may stand before the points.
macro_rules! of { () => { " [(of|for|to|through|on|from|with|using)] [the] [(points|data|data points|values|numbers|measurements)] [:] " } }

fn list(cx: &mut Cx, _: &[Expr]) -> R {
    let _ = cx;
    let row = |a: [&str; 3]| Expr::list(a.map(Expr::str).to_vec());
    let rows = [row(["curve", "formula", "for"])].into_iter().chain(curves::CURVES.iter().map(|c| { let mut t = c.text.replace(['{', '}'], "").replace("(x-", "(x - "); for l in c.letters { t = t.replace(&format!("+{}", l.0), &format!(" + {}", l.0)).replace(&format!("({}-", l.0), &format!("({} - ", l.0)); } row([c.name, &t, c.usage]) })).collect();
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows)])))
}
pub const AREA: Area = Area::new("fits", "Curves through data", &[
    // ---------- what people type ----------
    Entry::kind("FitPoints", "points: (1, 2), (2, 3), (3, 5), or two lists x 1 2 3 y 2 3 5, or values alone", read::is_points).read(read::points).said(read::said_points)
        .samples(&[("(1, 2), (2, 3), (3, 5), (4, 4)", "{{1, 2}, {2, 3}, {3, 5}, {4, 4}}"), ("x 1 2 3 y 2 4 7", "{{1, 2}, {2, 4}, {3, 7}}"), ("1, 2, 3, 4 and 2, 3, 5, 9", "{{1, 2}, {2, 3}, {3, 5}, {4, 9}}"), ("1 2, 2 4, 3 8.5", "{{1, 2}, {2, 4}, {3, 17/2}}")]),
    Entry::kind("FitCurve", "the name of a curve: line, parabola, exponential, power, logistic, degree 4", read::is_curve).read(read::curve).said(|e| match e.as_str().unwrap_or("") { c @ ("line" | "parabola" | "hyperbola") => c.into(), c => format!("{c} curve") }).samples(&[("line", "\"line\""), ("quadratic", "\"parabola\""), ("exponential", "\"exponential\"")]),
    Entry::kind("FitFormula", "a formula with letters to be found: y = a exp(-k t), a x^2 + b", read::is_formula).read(read::formula).samples(&[("y = a x^2 + b", "a x^2 + b"), ("y ~ a exp(-k x)", "a Exp[-k x]")]),
    Entry::kind("FitNumber", "a place on an axis: 5, x = 2.5", |e| read::num(e).is_some()).read(read::number).samples(&[("2", "2"), ("x = 2.5", "5/2")]),
    Entry::kind("FitSettled", "a line or curve that is given: y = 2 x + 1", read::is_settled).read(read::settled).samples(&[("y = 2 x + 1", "2 x + 1")]),
    Entry::kind("FitWeights", "how much each point counts: 1, 1, 2", read::is_weights).read(read::weights).samples(&[("1, 1, 2", "{1, 1, 2}")]),
    // ---------- fits ----------
    Entry::run("CurveFit[data: FitPoints, curve: FitCurve = \"line\", Weights -> List = {}] -> FittedModel", "the curve of this kind that comes nearest to the points, with the errors of its letters", Sampled, model::named).revision(2).cite(PUROMYCIN)
        .cards(&[("The curve and the points", "FitPlot[data, curve]"), ("What is left over", "ResidualPlot[#]"), ("Which curve fits?", "CompareCurves[data]")])
        .ask(&[
            "fit (a|an|the) {curve} (to|through) [the] [points] {data}",
            concat!("(fit|find|get|give|draw|calculate|make|put) [(me|us)] (a|an|the) {curve} [(curve|fit|regression|function|model)]", of!(), "{data}"),
            concat!("{curve} (fit|regression|curve fit|fitting|trendline|trend line|least squares|curve|model|interpolation fit|best fit)", of!(), "{data}"),
            "fit {data} (with|to|by|using) [(a|an|the)] {curve}", "(fit|regress|linreg) {data}",
            concat!("(best fit|best fitting|best-fit|least squares|least-squares|regression) {curve}", of!(), "{data}"),
            concat!("[(find|calculate|get|give me|what is|show|draw|work out|equation of|formula of|determine)] [the] [equation of] [the] (line of best fit|best fit line|best-fit line|best fitting line|line of least squares|least squares line|least-squares line|least squares regression line|regression line|linear regression|linreg|linear regression line|linear regression equation|regression equation|trendline equation|trend line equation|equation of the trendline|regression|least squares|least squares fit|trend line|trendline|linear trend|trend|linear fit|line fit|straight line fit|linear best fit|best fit|best line|ols|ols regression)", of!(), "{data}"),
            concat!("(slope and intercept|slope and y-intercept|y-intercept of the regression line|intercept of the regression line|y-intercept of the line of best fit|slope and intercept of the line|slope of the best fit line|slope of the regression line|slope of the line of best fit|slope of best fit line)", of!(), "{data}"),
            "[a] line (through|closest to|nearest to|that fits|that best fits) [the] [(points|data)] {data} [as well as possible]", "{curve} that (fits|best fits) [the] [points] {data}", "[my] [(data|points)] [(is|are)] {data} [.] (what|which) [straight] line (describes|fits) (it|them)", "(what|which) line (fits|best fits|fits best) {data}", "[equation of] [the] line that (best fits|fits|fits best) [the] [points] {data}",
        ])
        .examples(&[
            ("line of best fit (1,2),(2,3),(3,5)", "CurveFit[{{1, 2}, {2, 3}, {3, 5}}]"), ("Normal[CurveFit[{{1, 2}, {2, 3}, {3, 5}}]]", "3 x/2 + 1/3"), ("ModelValue[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}], \"Interval of a\"]", "{0.0991019098656297, 1.7008980901343708}"),
            ("linear regression x 1 2 3 y 2 4 6", "CurveFit[{{1, 2}, {2, 4}, {3, 6}}]"), ("exponential fit 1 2, 2 4, 3 8", "CurveFit[{{1, 2}, {2, 4}, {3, 8}}, \"exponential\"]"),
            ("fit a parabola to (0,1), (1,2), (2,5), (3,10), (4,18)", "CurveFit[{{0, 1}, {1, 2}, {2, 5}, {3, 10}, {4, 18}}, \"parabola\"]"), ("Normal[CurveFit[{{0, 1}, {1, 2}, {2, 5}, {3, 10}, {4, 18}}, \"parabola\"]]", "8 x^2/7 - 13 x/35 + 38/35"),
            ("ModelValue[CurveFit[{{0, 5}, {1, 3}, {2, 2}, {3, 1.1}, {4, 0.7}}, \"exponential\"], \"b\"]", "Around[-0.486789271021351, 0.015170426622]"),
            ("ModelValue[CurveFit[{{0.02, 76}, {0.02, 47}, {0.06, 97}, {0.06, 107}, {0.11, 123}, {0.11, 139}, {0.22, 159}, {0.22, 152}, {0.56, 191}, {0.56, 201}, {1.1, 207}, {1.1, 200}}, \"michaelis menten\"], \"a\"]", "Around[212.683743142536, 6.94715516004]"),
            ("ModelValue[CurveFit[{{0, 2}, {1, 4}, {2, 9}, {3, 18}, {4, 35}, {5, 58}, {6, 78}, {7, 90}, {8, 96}}, \"logistic\"], \"a\"]", "Around[101.045509876511, 0.699651789466]"),
            ("ModelValue[CurveFit[{{0.1, 98}, {0.3, 95}, {1, 85}, {3, 60}, {10, 28}, {30, 10}, {100, 4}}, \"dose response\"], \"b\"]", "Around[4.2651162888058, 0.092619235827]"),
            ("ModelValue[CurveFit[{{1, 0.5}, {2, 2}, {3, 6}, {4, 9.8}, {5, 7}, {6, 2.4}, {7, 0.6}}, \"gauss\"], \"b\"]", "Around[4.0886556311597, 0.0250332547564]"),
            ("ModelValue[CurveFit[{{1, 1}, {2, 3}, {3, 2}}, \"line\", Weights -> {1, 1, 2}], \"slope\"]", "Around[0.36363636363636365, 0.7713892158398701]"),
            ("ModelValue[CurveFit[{{1, 2}, {2, 3.9}, {3, 6.1}}, \"proportional\"], \"Says\"]", "\"y = 2.007 x\""), ("ModelValue[CurveFit[{{1, 3}, {2, 3}, {4, 3}}, \"logarithmic\"], \"Says\"]", "\"y = 3 + 0 ln(x)\""), ("CurveFit[{{1, 2}, {1, 3}, {1, 5}}]", "refused All points have the same x"), ("CurveFit[{{0, 2}, {1, 3}, {2, 5}}, \"power\"]", "refused only for x above 0"), ("CurveFit[{{1, 2}, {2, 3}}, \"parabola\"]", "refused need at least 3 points"),
        ]),
    Entry::means("WeightedFit[data: FitPoints, weights: FitWeights, curve: FitCurve = \"line\"] -> FittedModel", "the line or curve of best fit where some points count more than others", "CurveFit[data, curve, Weights -> weights]").cite(LEAST)
        .ask(&["weighted (fit|linear fit|line fit|regression|linear regression|least squares|line of best fit|least squares fit) (of|for|to|through) {data} (with weights|with the weights|weights|and weights) [(=|:)] {weights}", "weighted {curve} (fit|regression) (of|for|to|through) {data} (with weights|with the weights|weights|and weights) [(=|:)] {weights}"])
        .examples(&[("weighted linear fit of (1,1), (2,2), (3,4) with weights 1, 1, 2", "WeightedFit[{{1, 1}, {2, 2}, {3, 4}}, {1, 1, 2}]"), ("Normal[WeightedFit[{{1, 1}, {2, 2}, {3, 4}}, {1, 1, 2}]]", "17 x/11 - 8/11"), ("WeightedFit[{{1, 1}, {2, 2}, {3, 4}}, {1, 1}]", "refused")]),
    Entry::run("NonlinearModelFit[data: FitPoints, formula: FitFormula, Weights -> List = {}] -> FittedModel", "your own formula with the letters that bring it nearest to the points; x, t, s, n or z is taken for the data", Sampled, model::typed).revision(2).cite(SCIPY)
        .cards(&[("The curve and the points", "FitPlot[#]"), ("What is left over", "ResidualPlot[#]")])
        .ask(&[
            "fit [(the|a)] [(curve|formula|function|model|equation)] {formula} (to|through|for|with) [the] [(points|data|values)] [:] {data}", "fit {data} (to|with|by|using) [the] [(formula|function|model|curve)] {formula}",
            "(data|points) {data} (formula|model|curve|function) {formula}", "[find] (parameters|the parameters|the constants|the letters|the coefficients|coefficients) (in|of) {formula} (for|from|to fit) [the] [(points|data)] {data}", "[find] [the] (letters|parameters|constants|a and b|a, b and c) (so that|such that) {formula} fits [the] [(points|data)] {data}", "{formula} fit [(to|for|of)] {data}",
        ])
        .examples(&[
            ("fit y = a exp(-k t) to (0,5),(1,3),(2,2),(3,1.1),(4,0.7)", "NonlinearModelFit[{{0, 5}, {1, 3}, {2, 2}, {3, 11/10}, {4, 7/10}}, a Exp[-k t]]"), ("ModelValue[NonlinearModelFit[{{0, 5}, {1, 3}, {2, 2}, {3, 1.1}, {4, 0.7}}, a Exp[-k t]], \"k\"]", "Around[0.486789271021351, 0.015170426622]"),
            ("fit y1 ~ a x1^2 + b to (1,3),(2,9),(3,19)", "NonlinearModelFit[{{1, 3}, {2, 9}, {3, 19}}, a x^2 + b]"), ("Normal[NonlinearModelFit[{{1, 3}, {2, 9}, {3, 19}}, a x^2 + b]]", "2. x^2 + 1."),
            ("ModelValue[NonlinearModelFit[{{1, 2.1}, {2, 7.8}, {3, 18.5}, {4, 31}}, a x^b], \"b\"]", "Around[1.9189685117758, 0.0712954538512]"),
            ("ModelValue[NonlinearModelFit[{{1, 1}, {2, 3}, {3, 2}}, a x + b, Weights -> {1, 1, 2}], \"a\"]", "Around[0.36363636363636365, 0.7713892158398701]"),
            ("NonlinearModelFit[{{1, 2}, {2, 3}, {3, 5}}, a b x]", "refused other letters give a curve"), ("NonlinearModelFit[{{1, 2}, {2, 3}}, a x^2 + b x + c]", "refused need at least 3 points"),
        ]),
    Entry::run("NonlinearModelFit[data: FitPoints, formula: Formula, letters: List, x: Variable, Weights -> List = {}] -> FittedModel", "the same with the letters named, {a, k}, or with values to begin with, {{a, 1}, {k, 0.5}}, and the variable of the data", Sampled, model::lettered).cite(SCIPY)
        .cards(&[("The curve and the points", "FitPlot[#]"), ("What is left over", "ResidualPlot[#]")])
        .examples(&[("Normal[NonlinearModelFit[{{1, 3}, {2, 9}, {3, 19}}, a x^2 + c, {a, c}, x]]", "2. x^2 + 1."), ("NonlinearModelFit[{{0, 5}, {1, 3}, {2, 2}, {3, 1.1}, {4, 0.7}}, amp Exp[-rate u], {{amp, 5}, {rate, 1/2}}, u][\"rate\"]", "Around[0.486789271021351, 0.015170426622]"), ("NonlinearModelFit[{{1, 3}, {2, 9}, {3, 19}}, a x^2 + c, {a}, x]", "refused neither one of the letters")]),
    Entry::run("LinearModelFit[data: FitPoints, functions: Any = {1, x}, x: Variable = x, IncludeConstantBasis -> Truth = True, Weights -> List = {}] -> FittedModel", "the best sum of these functions of x, each times a number that is looked for", Machine, model::basis).cite(LEAST)
        .cards(&[("The curve and the points", "FitPlot[#]"), ("What is left over", "ResidualPlot[#]")])
        .examples(&[
            ("LinearModelFit[{{0, 1}, {1, 3}, {2, 2}, {3, 0}}, {1, Sin[x]}]", "LinearModelFit[{{0, 1}, {1, 3}, {2, 2}, {3, 0}}, {1, Sin[x]}, x]"), ("ModelValue[LinearModelFit[{{1, 2}, {2, 3}, {3, 5}}], \"b\"]", "Around[1.5, 0.28867513459481287]"),
            ("ModelValue[LinearModelFit[{{1, 1}, {2, 3}, {3, 2}}, {1, t}, t, Weights -> {1, 1, 2}], \"b\"]", "Around[0.36363636363636365, 0.7713892158398701]"), ("LinearModelFit[{{1, 2}, {2, 3}, {3, 5}}, {x, 2 x}]", "refused other letters give a curve"),
        ]),
    Entry::known("Fit[data: List, functions: List, x: Variable] -> Formula", "the best sum of these functions as a formula alone, without errors").examples(&[("Round[Fit[{{0, 1}, {1, 3}, {2, 5}}, {1, x}, x] /. x -> 10]", "21")]),
    Entry::known("FindFit[data: List, formula: Formula, letters: List, x: Variable] -> List", "the best letters of a formula as rules, without errors").examples(&[("Round[a /. FindFit[{{0, 1}, {1, 3}, {2, 5}}, a x + b, {a, b}, x]]", "2")]),
    Entry::run("HalfLifeFit[data: FitPoints] -> FittedModel", "the half-life, or the time to double, from measured points: the exponential curve that comes nearest", Sampled, |cx, a| model::about(cx, a, "exponential")).cite(SCIPY)
        .cards(&[("The curve and the points", "FitPlot[#]")])
        .ask(&["(half-life|half life|halflife|doubling time|decay rate|decay constant|growth rate|time constant) (from|of|for|to fit) [(the|these)] [(data|points|measurements|values)] [:] {data}"])
        .examples(&[("half-life from (0,100),(5,60),(10,37),(15,22)", "HalfLifeFit[{{0, 100}, {5, 60}, {10, 37}, {15, 22}}]"), ("ModelValue[HalfLifeFit[{{0, 80}, {3, 40}, {6, 20}}], \"half-life\"]", "3")]),
    Entry::run("EnzymeFit[data: FitPoints] -> FittedModel", "Vmax and Km of an enzyme from its speed at several amounts of substrate, by the curve itself and not by a straightened one", Sampled, |cx, a| model::about(cx, a, "michaelis menten")).cite(PUROMYCIN)
        .cards(&[("The curve and the points", "FitPlot[#]"), ("What is left over", "ResidualPlot[#]")])
        .ask(&["[(find|calculate|estimate|what is|what are|get)] [the] (km and vmax|vmax and km|km|vmax|michaelis constant|km vmax) (of|for|from) [(the|these)] [(data|points|values)] [:] {data}"])
        .examples(&[("km and vmax from (1,2.5),(2,4),(5,6.2),(10,7.7),(20,8.7)", "EnzymeFit[{{1, 5/2}, {2, 4}, {5, 31/5}, {10, 77/10}, {20, 87/10}}]"), ("ModelValue[EnzymeFit[{{0.02, 76}, {0.02, 47}, {0.06, 97}, {0.06, 107}, {0.11, 123}, {0.11, 139}, {0.22, 159}, {0.22, 152}, {0.56, 191}, {0.56, 201}, {1.1, 207}, {1.1, 200}}], \"b\"]", "Around[0.0641212816815671, 0.00828094949848]")]),
    Entry::run("EffectiveDoseFit[data: FitPoints] -> FittedModel", "EC50 or IC50: the dose of half the effect, from an S-shaped curve between two levels", Sampled, |cx, a| model::about(cx, a, "dose response")).cite(SCIPY)
        .cards(&[("The curve and the points", "FitPlot[#]"), ("What is left over", "ResidualPlot[#]")])
        .ask(&["[(find|calculate|estimate|what is|get)] [the] (ec50|ic50|ed50|ld50|ec 50|ic 50) (of|for|from) [(the|these)] [(data|points|values|dose response data)] [:] {data}"])
        .examples(&[("ic50 of (0.1,98),(0.3,95),(1,85),(3,60),(10,28),(30,10),(100,4)", "EffectiveDoseFit[{{1/10, 98}, {3/10, 95}, {1, 85}, {3, 60}, {10, 28}, {30, 10}, {100, 4}}]")]),
    Entry::run("RobustLine[data: FitPoints] -> Findings", "a line that a single wild point cannot pull away: the middle one of all slopes", Machine, join::robust).cite("P. K. Sen, Journal of the American Statistical Association 63 (1968); compared with SciPy 1.18.1, theilslopes")
        .cards(&[("The line of least squares", "CurveFit[data]")])
        .ask(&["(line of best fit|best fit line|linear regression|regression line) (ignoring|without|that ignores|not counting|robust to) [the] outliers [(of|for|through)] {data}", concat!("(robust line|robust fit|robust regression|robust linear regression|theil sen|theil-sen|theil sen line|theil-sen line|theil sen estimator|line with outliers|line that ignores outliers)", of!(), "{data}")])
        .examples(&[("robust line (1,2),(2,4),(3,5),(4,8),(5,10),(6,30)", "RobustLine[{{1, 2}, {2, 4}, {3, 5}, {4, 8}, {5, 10}, {6, 30}}]"), ("Lookup[Last[RobustLine[{{1, 2}, {2, 4}, {3, 5}, {4, 8}, {5, 10}, {6, 30}}]], {\"slope\", \"intercept\"}]", "{2, -0.5}"), ("RobustLine[{{1, 2}, {1, 4}, {1, 5}}]", "refused have no line")]),
    // ---------- what a fit says ----------
    Entry::run("Normal[model: FittedModel] -> Formula", "the formula of the fitted curve with its numbers", Exact, model::formula).cite("the formula is that of the fit").examples(&[("Normal[CurveFit[{{0, 1}, {1, 3}, {2, 5}}]]", "2 x + 1")]),
    Entry::run("ModelValue[model: FittedModel, name: Any] -> Any", "one figure of a fit by its letter or its name in the table: \"a\", \"RSquared\", \"Scatter\", \"Interval of a\", \"ParameterTable\"; with a number or a letter the curve there. m[\"RSquared\"] is the same as ModelValue[m, \"RSquared\"]", Exact, model::value).cite("the figures are those of the fit")
        .examples(&[("ModelValue[CurveFit[{{1, 2}, {2, 3}, {3, 5}}], \"RSquared\"]", "27/28"), ("ModelValue[CurveFit[{{1, 2}, {2, 3}, {3, 5}}], \"slope\"]", "Around[1.5, 0.28867513459481287]"), ("ModelValue[CurveFit[{{1, 2}, {2, 3}, {3, 5}}], \"p\"]", "refused has no figure")]),
    Entry::means("SlopeError[data: FitPoints] -> Any", "the slope of the line of best fit with its standard error behind ±", "ModelValue[CurveFit[data], \"slope\"]").cite(LEAST)
        .cards(&[("The line and the points", "FitPlot[data]"), ("95% interval", "SlopeInterval[data]")])
        .ask(&["(standard error|error|uncertainty|standard deviation) (of|in) [the] (slope|gradient) (of|for|from) [the] [(line of best fit|best fit line|regression line|line)] [(of|for|through)] {data}"])
        .examples(&[("standard error of the slope for (1,2), (2,3), (3,5), (4,4)", "Around[0.8, 0.4242640687119285]")]),
    Entry::means("SlopeInterval[data: FitPoints] -> List", "the 95% confidence interval for the slope of the line of best fit", "ModelValue[CurveFit[data], \"Interval of a\"]").cite(LEAST)
        .ask(&["[95%] confidence interval (of|for) [the] (slope|gradient) (of|for|from) [the] [(line of best fit|best fit line|regression line|line)] [(of|for|through)] {data}"])
        .examples(&[("95% confidence interval for the slope of (1,2), (2,3), (3,5), (4,4)", "{-1.0254609533779921, 2.625460953377992}"), ("SlopeInterval[{{1, 2}, {2, 3}}]", "refused has no figure")]),
    Entry::means("RSquared[data: FitPoints, curve: FitCurve = \"line\"] -> Number", "the share of the ups and downs of y that the curve follows, 1 if it goes through every point", "ModelValue[CurveFit[data, curve], \"RSquared\"]").cite("compared with NumPy")
        .cards(&[("The curve and the points", "FitPlot[data, curve]")])
        .ask(&[concat!("(r squared|r-squared|r^2|r2|r square|coefficient of determination|goodness of fit)", of!(), "{data}"), "how (good|well) (is|does) [(a|the)] {curve} [fit] (for|of|to|fit) [the] [(points|data)] {data}", concat!("(r squared|r-squared|r^2|r2|coefficient of determination) of [(a|an|the)] {curve} [(fit|curve|regression)]", of!(), "{data}")])
        .examples(&[("r squared of (1,2),(2,3),(3,5)", "27/28"), ("RSquared[{{1, 5}, {2, 5}, {3, 5}}]", "refused All y are equal"), ("RSquared[{{0, 1}, {1, 2}, {2, 5}, {3, 10}, {4, 18}}, \"parabola\"]", "3407/3409"), ("RSquared[{{1, 2.5}, {2, 3}, {3, 5}}]", "0.8928571428571429")]),
    Entry::run("ModelPredict[model: FittedModel, x: FitNumber] -> Findings", "the value of a fitted curve at a place, and between which values a new point would lie", Machine, model::predict).cite("Draper and Smith, Applied Regression Analysis; compared with NumPy")
        .examples(&[("ModelPredict[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}], 6]", "ModelPredict[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}], 6]"), ("Lookup[Last[ModelPredict[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}], 6]], \"95% range of a new point\"]", "{3.029823878013683, 10.370176121986317}"),
            ("Lookup[Last[ModelPredict[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}], 6]], \"95% range of the curve itself\"]", "{4.0437215397120545, 9.356278460287946}"), ("ModelPredict[FittedModel[Hold[f[x]], {}], 6]", "refused is no fit")]),
    Entry::means("PredictFrom[data: FitPoints, x: FitNumber, curve: FitCurve = \"line\"] -> Findings", "what y would be at another x, by the line or curve through the points, with the range for a new point", "ModelPredict[CurveFit[data, curve], x]").cite("Draper and Smith, Applied Regression Analysis; compared with NumPy")
        .cards(&[("The curve and the points", "FitPlot[data, curve]")])
        .ask(&[
            "(predict|estimate|forecast|extrapolate) the value (at|for|when) [x] [(is|=)] {x} (from|given|using|with|for) [the] [(points|data)] [:] {data}", "(predict|estimate|forecast|extrapolate|find) [the] [value of] [y] (at|for|when) [x] [(is|=)] {x} (from|given|using|with|for|if) [the] [(points|data)] [:] {data}", "(extrapolate|predict|forecast) [the] [(points|data)] {data} (to|at|for) [x] [=] {x}",
            "(line of best fit|best fit line|regression line|trend line|trendline|linear regression) (through|of|for) {data} at [x] [=] {x}", "(line of best fit|best fit line|regression line|trend line|trendline|linear regression) [(through|of|for)] {data} [,] [and] (predict|estimate) [y] (at|for|when) [x] [(is|=)] {x}", "(predict|forecast|extrapolate) {x} from {data}", "(what will the value be|what will y be|what will it be|what would y be|what is the value) (at|when|for|if) [x] [(is|=)] {x} (from|given|for|if) [the] [(points|data)] {data}",
            "(predict|estimate|forecast|extrapolate) [y] (at|for) [x] [=] {x} (from|with|using) [(a|an|the)] {curve} [(fit|curve|regression)] (of|to|through|for) {data}", "[what is] y (when|if|for) [x] [(is|=)] {x} (given|from) [the] [(points|data)] {data}", "if [the] [points are] {data} [,] [then] what is y (at|for|when|if) [x] [(is|=)] {x}",
        ])
        .examples(&[("predict y at x = 6 from (1,2),(2,3),(3,5),(4,4),(5,6)", "PredictFrom[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}, 6]"), ("if x is 1,2,3 and y is 2,4,6 what is y at 10", "PredictFrom[{{1, 2}, {2, 4}, {3, 6}}, 10]"), ("Lookup[Last[PredictFrom[{{1, 2}, {2, 4}, {3, 8}}, 5, \"exponential\"]], \"y\"]", "32")]),
    Entry::run("ModelInverse[model: FittedModel, y: FitNumber] -> Findings", "the way back: at which x a fitted curve has this value, as in reading a calibration curve", Sampled, model::back).cite("each x is put into the curve again")
        .examples(&[("Lookup[Last[ModelInverse[CurveFit[{{1, 2}, {2, 4}, {3, 6}}], 5]], \"x\"]", "2.5"), ("Lookup[Last[ModelInverse[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}, {5, 6}}], 5]], \"95% interval of x\"]", "{2.5106582587943636, 5.711563963427858}"), ("ReadBack[{{0, 0}, {1, 2}, {2, 4}}, 5]", "ModelInverse[CurveFit[{{0, 0}, {1, 2}, {2, 4}}], 5]"), ("ModelInverse[CurveFit[{{1, 2}, {2, 4}, {3, 6}}], 1000]", "refused does not reach")]),
    Entry::means("ReadBack[data: FitPoints, y: FitNumber, curve: FitCurve = \"line\"] -> Findings", "at which x the line or curve through the points reaches a value", "ModelInverse[CurveFit[data, curve], y]").cite("each x is put into the curve again")
        .cards(&[("The curve and the points", "FitPlot[data, curve]")])
        .ask(&["(at which x|for which x|when|where|at what x) (does|will|would) [the] (line|curve|trend|trend line|line of best fit|regression line) (through|of|for|to) {data} (reach|be|hit|equal|get to|cross) {y}", "(standard curve|calibration curve|calibration line) {data} [,] [find] x (for|when|at) [y] [=] {y}", "(read back|find x at|find x for|x for|x when) [y] [=] {y} (from|on|with) [the] [(calibration|calibration curve|calibration line|line|standard curve)] [(of|through)] {data}"])
        .examples(&[("when does the line through (1,2),(2,4),(3,6) reach 5", "ReadBack[{{1, 2}, {2, 4}, {3, 6}}, 5]"), ("Lookup[Last[ReadBack[{{1, 2}, {2, 4}, {3, 8}}, 5.656854249492381, \"exponential\"]], \"x\"]", "2.5")]),
    Entry::means("ResidualsOf[data: FitPoints, curve: FitCurve = \"line\"] -> List", "how far each point lies above the line or curve of best fit, or below it with a minus", "ModelResiduals[CurveFit[data, curve]]").cite("each is y less the value of the curve")
        .cards(&[("Picture", "ResidualPlot[CurveFit[data, curve]]")])
        .ask(&["[(find|calculate|get)] [the] residuals (of|for|from) [the] [(line of best fit|best fit line|regression line|linear regression|trend line|line)] [(of|for|through|to)] {data}"])
        .examples(&[("residuals of the line of best fit (1,2),(2,3),(4,9)", "ResidualsOf[{{1, 2}, {2, 3}, {4, 9}}]"), ("ResidualsOf[{{1, 2}, {2, 3}, {4, 9}}]", "{0.571428571428571, -0.857142857142857, 0.285714285714286}")]),
    Entry::run("ResidualsFrom[data: FitPoints, formula: FitSettled] -> List", "how far each point lies above a line or curve that you give, or below it with a minus", Exact, model::beside).cite("each is y less the value of the curve")
        .ask(&["[(find|calculate|get|what are)] [the] residuals (of|for|from) [the] [(line|curve|model|equation|function)] {formula} (for|with|and|at|of|from) [the] [(points|data)] [:] {data}"])
        .examples(&[("residuals of the line y = 2x + 1 for (1,3), (2,6), (3,7)", "{0, 1, 0}"), ("ResidualsFrom[{1, 2, 3}, 2 x]", "refused as pairs")]),
    Entry::run("ModelResiduals[model: FittedModel] -> List", "how far each point lies above the curve, or below it with a minus", Machine, model::residuals).revision(2).cite("each is y less the value of the curve").examples(&[("Round[60 ModelResiduals[CurveFit[{{1, 2}, {2, 3}, {3, 5}}]]]", "{10, -20, 10}"), ("ModelResiduals[CurveFit[{{1, 2}, {2, 3}, {4, 9}}]]", "{0.571428571428571, -0.857142857142857, 0.285714285714286}")]),
    Entry::run("CompareCurves[data: FitPoints, curves: List = {}] -> Findings", "which of several curves fits these points best, with a price on every letter", Sampled, model::compare).cite("H. Akaike (1974); C. Hurvich and C.-L. Tsai (1989)")
        .ask(&["(which|what) (curve|function|model|equation|type of curve|kind of curve|formula) (fits|best fits|fits best|describes|suits|matches) [(to|the)] [(data|points)] {data} [best]", concat!("(best curve|best fitting curve|best-fitting curve|curve of best fit|best curve fit|curve fit|curve fitting|find a curve|find a function|find a formula|best model|compare curves|compare fits)", of!(), "{data}"), "is {data} (linear or exponential|linear|exponential|exponential or linear|linear or quadratic|exponential growth|linear growth)"])
        .examples(&[("which curve fits (1,2.1),(2,7.8),(3,18.5),(4,31),(5,51),(6,72)", "CompareCurves[{{1, 21/10}, {2, 39/5}, {3, 37/2}, {4, 31}, {5, 51}, {6, 72}}]"), ("First[Last[CompareCurves[{{0, 5}, {1, 3}, {2, 2}, {3, 1.1}, {4, 0.7}, {5, 0.4}, {6, 0.3}}, {\"line\", \"exponential\"}]]]", "\"Says\" -> \"Exponential fits best of these: y = 4.989 e^(-0.4875 x)\""), ("CompareCurves[{{0, 5}, {1, 3}, {2, 2}, {3, 1.1}, {4, 0.7}, {5, 0.4}, {6, 0.3}}, {\"line\", \"exponential\"}]", "Findings[Hold[CompareCurves[{{0, 5}, {1, 3}, {2, 2}, {3, 1.1}, {4, 0.7}, {5, 0.4}, {6, 0.3}}, {\"line\", \"exponential\"}]], {\"Says\" -> \"Exponential fits best of these: y = 4.989 e^(-0.4875 x)\", \"exponential\" -> \"y = 4.989 e^(-0.4875 x); usual distance 0.06888; 0 behind the best\", \"line\" -> \"y = -0.7357 x + 3.993; usual distance 0.7033; 32.53 behind the best\"}]"), ("CompareCurves[{{1, 2}, {2, 3}, {3, 5}}]", "refused too few points")]),
    Entry::means("BetterCurve[data: FitPoints, one: FitCurve, other: FitCurve] -> Findings", "which of two curves fits these points better, with a price on every letter", "CompareCurves[data, {one, other}]").cite("H. Akaike (1974); C. Hurvich and C.-L. Tsai (1989)")
        .ask(&["(is|does|would) (a|an|the) {one} or (a|an|the) {other} [(the|a)] (better model|better fit|better|fit better|be better|better curve) (for|to|of) [the] [(points|data)] [:] {data}"])
        .examples(&[("is a line or a parabola the better model for (1,1.1), (2,3.9), (3,9.2), (4,15.8), (5,25.1), (6,36)", "CompareCurves[{{1, 11/10}, {2, 39/10}, {3, 46/5}, {4, 79/5}, {5, 251/10}, {6, 36}}, {\"line\", \"parabola\"}]")]),
    Entry::run("FitCurves[] -> Any", "the curves that are known by name, with their formulas", Exact, list).cite("the formulas are those that are fitted")
        .ask(&["(which curves can you fit|what curves can you fit|list of curves|types of regression|kinds of regression|types of curve fitting|fit curves)"]).examples(&[("types of regression", "FitCurves[]")]),
    // ---------- pictures ----------
    Entry::run("FitPlot[data: FitPoints, curve: FitCurve = \"line\", Frame -> List = {}] -> Drawing", "the points with the curve that fits them and its 95% band; pull a point, and the curve follows", Machine, model::pulled).cite("the curve is that of CurveFit")
        .ask(&["(plot|draw|show|graph) [the] (line of best fit|best fit line|regression line|trend line|trendline|fit) (of|for|through|to) {data}", "scatter plot (with|and) (line of best fit|trend line|trendline|regression line|best fit line) (of|for) {data}"])
        .examples(&[("draw the line of best fit for (1,2),(2,3),(3,5),(4,4)", "FitPlot[{{1, 2}, {2, 3}, {3, 5}, {4, 4}}]"), ("FitPlot[{{1, 2}, {2, 3}, {3, 5}, {4, 4}}, \"line\", Frame -> {{0, 5}, {0, 9}}]", "FitPlot[{{1, 2}, {2, 3}, {3, 5}, {4, 4}}, \"line\", Frame -> {{0, 5}, {0, 9}}]")]),
    Entry::run("FitPlot[model: FittedModel] -> Drawing", "the points of a fit with its curve and the 95% band", Machine, model::picture).cite("the curve is that of the fit").examples(&[("FitPlot[NonlinearModelFit[{{0, 5}, {1, 3}, {2, 2}, {3, 1}}, a Exp[-k t]]]", "FitPlot[NonlinearModelFit[{{0, 5}, {1, 3}, {2, 2}, {3, 1}}, a Exp[-k t]]]")]),
    Entry::run("ResidualPlot[model: FittedModel] -> Drawing", "how far each point lies above or below the curve; a bow or a wave in it means that another curve fits better", Machine, model::rests).cite("each is y less the value of the curve")
        .examples(&[("ResidualPlot[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}}]]", "ResidualPlot[CurveFit[{{1, 2}, {2, 3}, {3, 5}, {4, 4}}]]")]),
    // ---------- through every point ----------
    Entry::run("InterpolateAt[data: FitPoints, x: FitNumber] -> Number", "the value between two known points, on the straight line that joins them", Exact, join::between).cite("the rule of three")
        .laws(&["InterpolateAt[data, First[First[data]]] == Last[First[data]]"])
        .ask(&["(linear interpolation|interpolate|interpolation|linearly interpolate) (between|from|of|in|with|using|for) [the] [(points|table|data|values)] [:] {data} (at|for|to|when x is|when x =|where x =) [x] [=] {x}", "(interpolate|linear interpolation|linearly interpolate) [y] (at|for) [x] [=] {x} (between|from|in|with|using) {data}", "[(find|what is)] y (when|if|for|at) [x] [=] {x} by linear interpolation (from|between|with|of) {data}", "[what is] [the] value (halfway|between) {data} at [x] [=] {x}", "(interpolate|linear interpolation|linearly interpolate) {data} (at|for) [x] [=] {x}", "(interpolate|linear interpolation|linearly interpolate) {x} (between|from|in) {data}", "(interpolate|linear interpolation) {data} [,] x = {x}"])
        .examples(&[("interpolate between (1,10) and (3,20) at 2", "15"), ("linear interpolation x1=1 y1=10 x2=3 y2=20 x=2", "15"), ("linear interpolation (0,0),(10,5),(20,30) at x = 14", "15"), ("InterpolateAt[{{1, 2}, {2, 5}, {4, 6}}, 3]", "11/2"), ("InterpolateAt[{{1, 2}, {2, 5}}, 3]", "refused outside of the points"), ("InterpolateAt[{{1, 2}, {1, 5}}, 1]", "refused same x")]),
    Entry::known("Interpolation[data: List] -> Any", "a function through all points, of the third degree between them").examples(&[("Interpolation[{1, 4, 9, 16}][5/2]", "25/4")]),
    Entry::run("CubicSpline[data: FitPoints] -> Formula", "the smooth curve through all points, piece by piece: a natural cubic spline", Exact, join::spline).cite("compared with SciPy 1.18.1, CubicSpline with natural ends")
        .cards(&[("Picture", "SplinePlot[data]")])
        .ask(&["(cubic spline|spline|natural spline|natural cubic spline|smooth curve|spline interpolation|cubic spline interpolation|cubic interpolation) [(of|for|to|through|with|on)] [the] [(points|data)] [:] {data}"])
        .examples(&[("cubic spline through (0,0),(1,1),(2,0)", "Piecewise[{{-x^3/2 + 3 x/2, 0 <= x <= 1}, {x^3/2 - 3 x^2 + 9 x/2 - 1, 1 <= x <= 2}}, Indeterminate]"), ("CubicSpline[{{0, 0}, {0, 1}}]", "refused same x")]),
    Entry::run("SplineAt[data: FitPoints, x: FitNumber] -> Number", "the value of the natural cubic spline through the points at a place", Exact, join::spline_at).cite("compared with SciPy 1.18.1, CubicSpline with natural ends")
        .cards(&[("Picture", "SplinePlot[data]")])
        .ask(&["(cubic spline|spline|natural spline|natural cubic spline|spline interpolation|cubic spline interpolation|cubic interpolation) [(of|for|to|through|with|on|between)] [the] [(points|data)] [:] {data} at [x] [=] {x}"])
        .examples(&[("spline through (0,0),(1,1),(2,0),(3,2) at 1.5", "17/40"), ("SplineAt[{{0, 0}, {1, 1}, {2, 0}, {3, 2}}, 5/2]", "13/20"), ("SplineAt[{{0, 0}, {1, 1}}, 2]", "refused outside of the points")]),
    Entry::run("SplinePlot[data: FitPoints] -> Drawing", "the natural cubic spline through the points, drawn", Machine, join::spline_plot).cite("compared with SciPy 1.18.1, CubicSpline with natural ends").examples(&[("SplinePlot[{{0, 0}, {1, 1}, {2, 0}}]", "SplinePlot[{{0, 0}, {1, 1}, {2, 0}}]")]),
    Entry::run("BezierPoint[points: FitPoints, t: Any] -> Any", "a point of the curve of Bézier with these points, as drawing programs and fonts use it: t runs from 0 to 1; with a letter for t, its two formulas", Exact, join::bezier).cite("P. de Casteljau (1959); P. Bézier (1968)")
        .cards(&[("Picture", "BezierPlot[points]")])
        .examples(&[("BezierPoint[{{0, 0}, {1, 2}, {3, 0}}, 1/2]", "{5/4, 1}"), ("BezierPoint[{{0, 0}, {1, 2}, {3, 0}}, t]", "{t^2 + 2 t, 4 t - 4 t^2}"), ("BezierPoint[{{0, 0}, {1, 2}}, 2]", "refused between 0")]),
    Entry::run("BezierPlot[points: FitPoints, Frame -> List = {}] -> Drawing", "a curve of Bézier; pull its points and see how it follows", Machine, join::bezier_picture).cite("P. de Casteljau (1959); P. Bézier (1968)")
        .ask(&["[(draw|plot|show)] [a] (bezier curve|bezier|bézier curve|cubic bezier|quadratic bezier) [(with|of|for|through|from)] [the] [(points|control points)] {points}"])
        .examples(&[("bezier curve (0,0),(1,2),(3,3),(4,0)", "BezierPlot[{{0, 0}, {1, 2}, {3, 3}, {4, 0}}]"), ("BezierPlot[{{0, 0}, {1, 2}, {3, 0}}, Frame -> {{-1, 4}, {-1, 3}}]", "BezierPlot[{{0, 0}, {1, 2}, {3, 0}}, Frame -> {{-1, 4}, {-1, 3}}]")]),
    // ---------- how a line is worked out ----------
    Entry::rule("MeansFirst", "take the average of all x and of all y", "x", "Mean[x]").hint("Through which point does every line of best fit go?"),
    Entry::rule("SlopeFromSums", "divide the sum of the products of both distances from the averages by the sum of the squares of the distances in x", "s/t", "s/t").hint("Write beside each point how far its x and its y are from their averages."),
    Entry::rule("LineThroughMeans", "the line goes through the two averages, which gives where it crosses the axis", "y - a x", "b").hint("Put the averages into y = a x + b."),
    Entry::rule("WayAlong", "work out which part of the way from the left point to the right one has been gone", "(x - p)/(r - p)", "t").hint("How far is it from one known x to the next, and how far to yours?"),
    Entry::rule("SamePartOfRise", "go the same part of the way from the one y to the other", "q + t (s - q)", "y").hint("On a straight line x and y have gone the same part of their ways."),
    // ---------- still to come ----------
    Entry::planned("LocalSmooth[data: FitPoints] -> List", "a smooth curve without a formula, by local lines (LOESS)").ask(&[concat!("(loess|lowess|smoothing spline|smooth the data|local regression)", of!(), "{data}")]),
    Entry::planned("BSplineFunction[points: List] -> Any", "a smooth curve that follows a row of points in the plane without touching them"),
]);
