//! `quod_special` as entries of the function table.
use crate::numeric::{known, middle};
use crate::old::function;
use quod_engine::names::known as taught;
use quod_code::{compile, nonzero, Numeric, Shared};
use quod_expr::{sym, Expr, Node};
use quod_kernel::{Basis, Cx, Function, Out, Stop};
use quod_num::{ComplexBall, Iv, Rat, RealBall, C64};
use quod_special::{enclose, eval_with_budget, exact, fast, info, Arg, Why};
use std::sync::{Arc, OnceLock};

pub struct Special {
    name: &'static str,
    /// Partial derivatives for calls with as many arguments as there are entries.
    slopes: &'static [&'static str],
    made: [OnceLock<Option<Shared>>; 4],
}
impl Special {
    const fn new(name: &'static str, slopes: &'static [&'static str]) -> Special {
        Special { name, slopes, made: [const { OnceLock::new() }; 4] }
    }
    pub fn arity(name: &str) -> Option<&'static [usize]> {
        info(name).map(|i| i.arity)
    }
}
impl Numeric for Special {
    fn name(&self) -> &str {
        self.name
    }
    fn real(&self, x: &[f64]) -> f64 {
        // `fast` says by its error whether 0 is the value or only what is left of it.
        fast(self.name, x).map_or(f64::NAN, |v| if v.value != 0.0 { nonzero(v.value) } else if v.error == 0.0 { 0.0 } else { f64::NAN })
    }
    fn ball(&self, x: &[RealBall]) -> Option<RealBall> {
        if let Some(r) = x.iter().map(|b| b.is_exact().then(|| b.mid_rat())?).collect::<Option<Vec<Rat>>>().and_then(|x| exact(self.name, &x)?.as_rat()) {
            return Some(RealBall::rat(&r));
        }
        let v = enclose(self.name, &x.iter().cloned().map(ComplexBall::real).collect::<Vec<_>>())?;
        v.is_real().then_some(v.re)
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        let end = |x: f64| Rat::from_f64(x);
        let v = self.ball(&x.iter().map(|x| Some(RealBall::interval(&end(x.lo())?, &end(x.hi())?))).collect::<Option<Vec<_>>>()?)?;
        let (lo, hi) = v.bounds()?;
        let v = Iv::new(lo.to_f64().next_down(), hi.to_f64().next_up());
        v.is_bounded().then_some(v)
    }
    fn complex(&self, x: &[C64]) -> Option<C64> {
        middle(&self.complex_ball(&x.iter().map(|z| ComplexBall::new(RealBall::f64(z.re), RealBall::f64(z.im))).collect::<Vec<_>>())?)
    }
    fn complex_ball(&self, x: &[ComplexBall]) -> Option<ComplexBall> {
        if x.iter().all(|z| z.is_real()) {
            if let Some(v) = self.ball(&x.iter().map(|z| z.re.clone()).collect::<Vec<_>>()) {
                return Some(ComplexBall::real(v));
            }
        }
        enclose(self.name, x)
    }
    fn partial(&self, k: usize) -> Option<Shared> {
        self.made.get(k)?.get_or_init(|| {
            let d = quod_expr::parse(self.slopes.get(k)?).ok()?;
            let vars: Vec<Expr> = (0..self.slopes.len()).map(|k| Expr::sym(&format!("x{k}"))).collect();
            let body = d.args_if(sym::FUNCTION)?.first()?.rebuild_with(&|t| vars.get(usize::try_from(t.args_if(sym::SLOT)?.first()?.as_i64()? - 1).ok()?).cloned(), &mut |e| e);
            compile(&[body], &vars, &known).ok().map(Arc::new)
        }).clone()
    }
}
/// The limits for an argument that grows without bound along the real line.
fn far(name: &str, a: &[Expr]) -> Option<Expr> {
    let (x, first) = a.split_last()?;
    let up = crate::improper::is_up(x)?;
    let (pi, whole) = (Expr::symbol(sym::PI), |k: i64| Some(Expr::from(k)));
    let half = |k: i64| Some(Expr::frac(k, 2));
    match (name, first, up) {
        ("Erf", [], _) => whole(if up { 1 } else { -1 }),
        ("Erfc", [], _) => whole(if up { 0 } else { 2 }),
        ("FresnelS" | "FresnelC", [], _) => half(if up { 1 } else { -1 }),
        ("SinIntegral", [], _) => Some(Expr::fn2(sym::TIMES, Expr::frac(if up { 1 } else { -1 }, 2), pi)),
        ("ExpIntegralEi", [], true) | ("LogGamma", [], true) | ("LogIntegral", [], true) => Some(Expr::symbol(sym::INFINITY)),
        ("ExpIntegralEi", [], false) | ("CosIntegral", [], true) | ("AiryAi", [], _) | ("AiryAiPrime", [], true) | ("AiryBi", [], false) => whole(0),
        ("BesselJ" | "BesselY" | "BesselK", [n], true) | ("ExpIntegralE", [n], true) | ("GammaRegularized", [n], true) | ("Gamma", [n], true) if n.as_rat().is_some() => whole(0),
        ("Zeta", [], true) | ("DirichletEta" | "DirichletBeta", [], true) => whole(1),
        _ => None,
    }
}
/// Well-known values at rational arguments; poles; zeros of symmetry. Everything else stays as it is.
fn rule(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Out, Stop> {
    if let Some(v) = far(name, a) {
        return Ok(Out::Done(v));
    }
    let Some(q) = a.iter().map(|x| x.as_rat().filter(|_| !matches!(x.node(), Node::Dec(..)))).collect::<Option<Vec<Rat>>>() else {
        // The engine has rules for a few of them, such as Erf[-x] = -Erf[x].
        return if taught(name) { function(cx, name, a) } else { Ok(Out::Same) };
    };
    if let Some(v) = exact(name, &q).filter(|v| v.head_name() != Some(name)) {
        cx.spend(1000)?;
        return Ok(Out::Eval(v));
    }
    // A small budget: only the first look at the arguments is wanted.
    let args: Vec<Arg> = q.into_iter().map(Arg::Exact).collect();
    let why = eval_with_budget(name, &args, 1, 10_000);
    cx.spend(10_000)?;
    Ok(match why {
        Err(Why::Pole(_)) => Out::Done(Expr::sym("ComplexInfinity")),
        Err(Why::Undefined(_)) => Out::Done(Expr::sym("Indeterminate")),
        _ => Out::Same,
    })
}
macro_rules! special {
    ($($n:ident $lo:literal $hi:literal $d:tt $domain:literal $usage:literal $q:literal => $a:literal;)*) => {
        #[allow(non_upper_case_globals)]
        mod with {
            $(pub static $n: super::Special = super::Special::new(stringify!($n), &$d);)*
        }
        pub const ALL: &[&Special] = &[$(&with::$n),*];
        pub const FUNCTIONS: &[Function] = &[$(
            Function::new(stringify!($n), $usage).args($lo, $hi).numeric(&with::$n).derivative(&$d).domain($domain).run(Basis::Taught, |cx, a| rule(cx, stringify!($n), a)).examples(&[($q, $a)])
        ),*];
    };
}
special! {
    Gamma 1 3 ["Gamma[#] PolyGamma[0,#]&"] "# > 0 || !Element[#, Integers] &" "Gamma[z] is the gamma function; Gamma[a, z] is the upper incomplete function; Gamma[a, x, y] the difference of two" "Gamma[5]" => "24";
    Factorial 1 1 ["Gamma[#+1] PolyGamma[0,#+1]&"] "# > -1 || !Element[#, Integers] &" "n! is the product of the numbers from 1 to n" "Factorial[5]" => "120";
    LogGamma 1 1 ["PolyGamma[0,#]&"] "# > 0 || !Element[#, Integers] &" "LogGamma[z] is the logarithm of Gamma, continuous from the positive axis" "LogGamma[1]" => "0";
    GammaRegularized 2 2 ["None", "-Exp[-#2] #2^(#1-1)/Gamma[#1]&"] "" "GammaRegularized[a, z] is Gamma[a, z]/Gamma[a]" "D[GammaRegularized[2,x],x]" => "-x E^(-x)";
    PolyGamma 1 2 ["None", "PolyGamma[#1+1,#2]&"] "#2 > 0 || !Element[#2, Integers] || !Element[#1, Integers] &" "PolyGamma[z] is the digamma function; PolyGamma[n, z] its n-th derivative" "PolyGamma[0,1]" => "-EulerGamma";
    HarmonicNumber 1 1 ["PolyGamma[1,#+1]&"] "# > -1 || !Element[#, Integers] &" "HarmonicNumber[n] is 1 + 1/2 + ... + 1/n, extended to all numbers" "HarmonicNumber[4]" => "25/12";
    Beta 2 2 ["Beta[#1,#2] (PolyGamma[0,#1]-PolyGamma[0,#1+#2])&", "Beta[#1,#2] (PolyGamma[0,#2]-PolyGamma[0,#1+#2])&"] "" "Beta[a, b] is Gamma[a] Gamma[b]/Gamma[a + b]" "Beta[2,3]" => "1/12";
    Binomial 2 2 ["Binomial[#1,#2] (PolyGamma[0,#1+1]-PolyGamma[0,#1-#2+1])&", "Binomial[#1,#2] (PolyGamma[0,#1-#2+1]-PolyGamma[0,#2+1])&"] "" "Binomial[n, k] for numbers that are not whole is Gamma[n + 1]/(Gamma[k + 1] Gamma[n - k + 1])" "Binomial[5,2]" => "10";
    BetaRegularized 3 3 ["(1-#1)^(#3-1) #1^(#2-1)/Beta[#2,#3]&", "None", "None"] "" "BetaRegularized[z, a, b] is the incomplete beta function divided by the complete one" "D[BetaRegularized[x,2,1],x]" => "2 x";
    Erf 1 2 ["2 Exp[-#^2]/Sqrt[Pi]&"] "" "Erf[z] is the error function" "Erf[0]" => "0";
    Erfc 1 1 ["-2 Exp[-#^2]/Sqrt[Pi]&"] "" "Erfc[z] is 1 - Erf[z], accurate where it is tiny" "Erfc[0]" => "1";
    Erfi 1 1 ["2 Exp[#^2]/Sqrt[Pi]&"] "" "Erfi[z] is the imaginary error function" "Erfi[0]" => "0";
    FresnelS 1 1 ["Sin[Pi #^2/2]&"] "" "FresnelS[x] is the integral of Sin[Pi t^2/2] from 0 to x" "FresnelS[0]" => "0";
    FresnelC 1 1 ["Cos[Pi #^2/2]&"] "" "FresnelC[x] is the integral of Cos[Pi t^2/2] from 0 to x" "FresnelC[0]" => "0";
    ExpIntegralEi 1 1 ["Exp[#]/#&"] "# != 0 &" "ExpIntegralEi[x] is the integral of E^t/t up to x" "D[ExpIntegralEi[x],x]" => "E^x/x";
    ExpIntegralE 2 2 ["None", "-ExpIntegralE[#1-1,#2]&"] "#2 != 0 || #1 > 1 &" "ExpIntegralE[n, z] is the integral of E^(-z t)/t^n from 1 to infinity" "ExpIntegralE[3,0]" => "1/2";
    LogIntegral 1 1 ["1/Log[#]&"] "# != 1 &" "LogIntegral[x] is the integral of 1/Log[t] from 0 to x" "LogIntegral[0]" => "0";
    SinIntegral 1 1 ["Sin[#]/#&"] "" "SinIntegral[x] is the integral of Sin[t]/t from 0 to x" "SinIntegral[0]" => "0";
    CosIntegral 1 1 ["Cos[#]/#&"] "# != 0 &" "CosIntegral[x] is minus the integral of Cos[t]/t from x to infinity" "D[CosIntegral[x],x]" => "Cos[x]/x";
    SinhIntegral 1 1 ["Sinh[#]/#&"] "" "SinhIntegral[x] is the integral of Sinh[t]/t from 0 to x" "SinhIntegral[0]" => "0";
    CoshIntegral 1 1 ["Cosh[#]/#&"] "# != 0 &" "CoshIntegral[x] is the hyperbolic cosine integral" "D[CoshIntegral[x],x]" => "Cosh[x]/x";
    Zeta 1 2 ["None"] "# != 1 &" "Zeta[s] is the sum of 1/n^s, extended to all numbers but 1; Zeta[s, a] sums 1/(n + a)^s" "Zeta[2]" => "Pi^2/6";
    HurwitzZeta 2 2 ["None", "-#1 HurwitzZeta[#1+1,#2]&"] "#1 != 1 &" "HurwitzZeta[s, a] is the sum of (n + a)^(-s)" "HurwitzZeta[0,1/4]" => "1/4";
    DirichletEta 1 1 ["None"] "" "DirichletEta[s] is 1 - 2^(-s) + 3^(-s) - ..." "DirichletEta[1]" => "Log[2]";
    DirichletBeta 1 1 ["None"] "" "DirichletBeta[s] is 1 - 3^(-s) + 5^(-s) - ..." "DirichletBeta[1]" => "Pi/4";
    PolyLog 2 2 ["None", "PolyLog[#1-1,#2]/#2&"] "#2 != 1 || #1 > 1 &" "PolyLog[s, z] is the sum of z^n/n^s" "PolyLog[2,1]" => "Pi^2/6";
    BesselJ 2 2 ["None", "(BesselJ[#1-1,#2]-BesselJ[#1+1,#2])/2&"] "#2 != 0 || #1 >= 0 || Element[#1, Integers] &" "BesselJ[n, z] is the Bessel function of the first kind" "BesselJ[0,0]" => "1";
    BesselY 2 2 ["None", "(BesselY[#1-1,#2]-BesselY[#1+1,#2])/2&"] "#2 != 0 || #1 < 0 && Element[#1 - 1/2, Integers] &" "BesselY[n, z] is the Bessel function of the second kind" "D[BesselY[0,x],x]" => "(BesselY[-1,x]-BesselY[1,x])/2";
    BesselI 2 2 ["None", "(BesselI[#1-1,#2]+BesselI[#1+1,#2])/2&"] "#2 != 0 || #1 >= 0 || Element[#1, Integers] &" "BesselI[n, z] is the modified Bessel function of the first kind" "BesselI[0,0]" => "1";
    BesselK 2 2 ["None", "-(BesselK[#1-1,#2]+BesselK[#1+1,#2])/2&"] "#2 != 0 &" "BesselK[n, z] is the modified Bessel function of the second kind" "BesselK[1/2,2]" => "Sqrt[Pi]/2 E^(-2)";
    AiryAi 1 1 ["AiryAiPrime[#]&"] "" "AiryAi[z] is the solution of y'' = z y that decays" "D[AiryAi[x],x]" => "AiryAiPrime[x]";
    AiryBi 1 1 ["AiryBiPrime[#]&"] "" "AiryBi[z] is the solution of y'' = z y that grows" "D[AiryBi[x],x]" => "AiryBiPrime[x]";
    AiryAiPrime 1 1 ["# AiryAi[#]&"] "" "AiryAiPrime[z] is the derivative of AiryAi" "D[AiryAiPrime[x],x]" => "x AiryAi[x]";
    AiryBiPrime 1 1 ["# AiryBi[#]&"] "" "AiryBiPrime[z] is the derivative of AiryBi" "D[AiryBiPrime[x],x]" => "x AiryBi[x]";
    Hypergeometric0F1 2 2 ["None", "Hypergeometric0F1[#1+1,#2]/#1&"] "#1 > 0 || !Element[#1, Integers] &" "Hypergeometric0F1[b, z] is a confluent hypergeometric function" "Hypergeometric0F1[2,0]" => "1";
    Hypergeometric1F1 3 3 ["None", "None", "#1/#2 Hypergeometric1F1[#1+1,#2+1,#3]&"] "" "Hypergeometric1F1[a, b, z] is Kummer's confluent hypergeometric function" "Hypergeometric1F1[2,2,1]" => "E";
    Hypergeometric2F1 4 4 ["None", "None", "None", "#1 #2/#3 Hypergeometric2F1[#1+1,#2+1,#3+1,#4]&"] "" "Hypergeometric2F1[a, b, c, z] is Gauss's hypergeometric function" "Hypergeometric2F1[1,1,1,1/2]" => "2";
    EllipticK 1 1 ["(EllipticE[#]-(1-#) EllipticK[#])/(2 # (1-#))&"] "# != 1 &" "EllipticK[m] is the complete elliptic integral of the first kind, with the parameter m = k^2" "EllipticK[0]" => "Pi/2";
    EllipticE 1 1 ["(EllipticE[#]-EllipticK[#])/(2 #)&"] "" "EllipticE[m] is the complete elliptic integral of the second kind, with the parameter m = k^2" "EllipticE[1]" => "1";
    ArithmeticGeometricMean 2 2 ["None", "None"] "" "ArithmeticGeometricMean[a, b] is the common limit of repeated arithmetic and geometric means" "ArithmeticGeometricMean[2,2]" => "2";
    ProductLog 1 2 ["ProductLog[#]/(# (1+ProductLog[#]))&"] "" "ProductLog[z] is the solution w of w E^w = z; ProductLog[k, z] is another branch" "ProductLog[0]" => "0";
    EllipticTheta 3 3 ["None", "None", "None"] "" "EllipticTheta[k, z, q] is the theta function of number k = 1, 2, 3 or 4, for q between -1 and 1" "EllipticTheta[3,0,0]" => "1";
}
