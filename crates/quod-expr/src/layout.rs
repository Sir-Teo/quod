//! Two-dimensional math layout, rendered to MathML (browsers) or TeX (papers).
use crate::print::{abs_term, dec_text, display_terms, fraction_parts, is_negative, real_text};
use crate::{Expr, Node};
use quod_num::{Int, Rat};

/// A small box language for typeset math.
#[derive(Clone, Debug)]
pub enum MBox {
    Id(String),
    Upright(String),
    Num(String),
    Op(String),
    Text(String),
    Row(Vec<MBox>),
    Frac(Box<MBox>, Box<MBox>),
    Sup(Box<MBox>, Box<MBox>),
    Sub(Box<MBox>, Box<MBox>),
    Sqrt(Box<MBox>),
    Root(Box<MBox>, Box<MBox>),
    Fence(&'static str, Box<MBox>, &'static str),
    /// operator, below, above
    Big(&'static str, Option<Box<MBox>>, Option<Box<MBox>>),
    Under(&'static str, Box<MBox>),
    Table(Vec<Vec<MBox>>),
    /// Function application: no visible operator.
    Apply(Box<MBox>, Box<MBox>),
}
use MBox::*;

fn id(s: &str) -> MBox {
    const G: &[(&str, &str)] = &[
        ("Pi", "π"), ("Infinity", "∞"), ("E", "e"), ("I", "i"), ("alpha", "α"), ("beta", "β"), ("gamma", "γ"),
        ("delta", "δ"), ("epsilon", "ε"), ("zeta", "ζ"), ("eta", "η"), ("theta", "θ"), ("kappa", "κ"),
        ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"),
        ("phi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("EulerGamma", "γ"), ("GoldenRatio", "φ"),
        ("Degree", "°"),
    ];
    if let Some((_, g)) = G.iter().find(|(a, _)| *a == s) {
        return if matches!(s, "E" | "I" | "Pi") { Upright(g.to_string()) } else { Id(g.to_string()) };
    }
    if s.chars().count() == 1 { return Id(s.into()) }
    // l1 and theta2 are letters with a number, and ptheta1 is the momentum p of theta1
    let head = s.trim_end_matches(|c: char| c.is_ascii_digit());
    let letter = |t: &str| t.chars().count() == 1 && t.chars().all(char::is_alphabetic) || G.iter().any(|(a, _)| *a == t && t.starts_with(|c: char| c.is_ascii_lowercase()));
    if head.len() < s.len() && s.len() < head.len() + 3 && letter(head) { return Sub(Box::new(if head.len() > 1 { id(head) } else { Id(head.into()) }), Box::new(Num(s[head.len()..].into()))) }
    if let Some(of) = head.strip_prefix('p').filter(|t| matches!(*t, "theta" | "phi" | "psi")) { return Sub(Box::new(Id("p".into())), Box::new(id(&s[s.len() - of.len() - (s.len() - head.len())..]))) }
    Upright(s.into())
}
fn op(s: &str) -> MBox {
    Op(s.into())
}
fn paren(b: MBox) -> MBox {
    Fence("(", Box::new(b), ")")
}
fn commas(a: &[Expr]) -> MBox {
    let mut v = vec![];
    for (i, x) in a.iter().enumerate() {
        if i > 0 {
            v.push(op(","));
        }
        v.push(lay(x, 0));
    }
    Row(v)
}
fn fname(h: &str) -> Option<&'static str> {
    Some(match h {
        "Sin" => "sin", "Cos" => "cos", "Tan" => "tan", "Sec" => "sec", "Csc" => "csc", "Cot" => "cot",
        "ArcSin" => "arcsin", "ArcCos" => "arccos", "ArcTan" => "arctan", "Sinh" => "sinh", "Cosh" => "cosh",
        "Tanh" => "tanh", "ArcSinh" => "arcsinh", "ArcCosh" => "arccosh", "ArcTanh" => "arctanh", "Log" => "ln",
        "Exp" => "exp", "Erf" => "erf", "Max" => "max", "Min" => "min", "GCD" => "gcd", "LCM" => "lcm",
        "Det" => "det", "Tr" => "tr", "Sign" => "sgn", "Gamma" => "Γ",
        _ => return None,
    })
}
/// The variable-and-range part shared by integrals and sums.
fn range(e: &Expr) -> (MBox, Option<(MBox, MBox)>) {
    match e.args_of("List") {
        Some([x, a, b]) => (lay(x, 0), Some((lay(a, 0), lay(b, 0)))),
        Some([x, b]) => (lay(x, 0), Some((Num("1".into()), lay(b, 0)))),
        _ => (lay(e, 500), None),
    }
}
/// A number that is not negative, cut like a formula that is too large.
fn num(n: &Int) -> MBox {
    let mut t = n.leading_text(LONGEST + 1);
    if t.len() > LONGEST {
        t.truncate(LONGEST);
        t.push('…');
    }
    Num(t)
}
/// Precedences: 0 anything, 310 sum, 400 product, 500 tight, 590 power base.
fn lay(e: &Expr, min: u32) -> MBox {
    let wrap = |p: u32, b: MBox| if p < min { paren(b) } else { b };
    match (e.head_name(), e.args()) {
        (Some("HoldForm" | "Defer" | "StandardForm" | "TraditionalForm" | "OutputForm"), [x]) => return lay(x, min),
        (Some("FullForm" | "InputForm" | "TeXForm" | "Short"), _) => if let Some(t) = crate::dressed(e) {
            return Text(t);
        },
        _ => {}
    }
    let (h, a) = match e.node() {
        Node::Int(n) => {
            let b = num(&n.abs());
            return if n.is_neg() { wrap(310, Row(vec![op("−"), b])) } else { b };
        }
        Node::Rat(r) => {
            let f = Frac(Box::new(num(&r.num().abs())), Box::new(num(r.den())));
            return if r.is_neg() { wrap(310, Row(vec![op("−"), f])) } else { wrap(450, f) };
        }
        Node::Real(_) | Node::Dec(..) => {
            let s = match e.node() {
                Node::Real(x) => real_text(*x),
                Node::Dec(r, d) => dec_text(r, *d),
                _ => unreachable!(),
            };
            let (neg, s) = s.strip_prefix('-').map_or((false, s.as_str()), |t| (true, t));
            let b = match s.split_once("*^") {
                Some((m, x)) => Row(vec![
                    Num(m.trim_end_matches('.').into()),
                    op("×"),
                    Sup(Box::new(Num("10".into())), Box::new(Num(x.replace('-', "−")))),
                ]),
                None => Num(s.trim_end_matches('.').into()),
            };
            return if neg { wrap(310, Row(vec![op("−"), b])) } else { b };
        }
        Node::Str(s) => return Text(s.to_string()),
        Node::Sym(s) => return id(s.name()),
        Node::Fn(h, a) => (h, a),
    };
    let name = h.as_sym().map_or("", |s| s.name());
    match (name, a.len()) {
        ("Plus", 2..) => {
            let mut v = vec![];
            for (i, t) in display_terms(a).iter().enumerate() {
                let neg = is_negative(t);
                if i > 0 {
                    v.push(op(if neg { "−" } else { "+" }));
                } else if neg {
                    v.push(op("−"));
                }
                v.push(lay(&abs_term(t), 311));
            }
            wrap(310, Row(v))
        }
        ("Times", 2..) => {
            let (neg, n, d) = fraction_parts(e);
            let prod = |fs: &[Expr], solo: u32| -> MBox {
                if fs.is_empty() {
                    return Num("1".into());
                }
                if fs.len() == 1 {
                    return lay(&fs[0], solo);
                }
                let mut v = vec![];
                for (i, f) in fs.iter().enumerate() {
                    if i > 0 {
                        let digit = |e: &Expr| e.base_exp().0.is_number() && e.base_exp().1.as_rat().is_none_or(|r| r.is_int());
                        // A thin space separates factors; a dot is needed only between digits.
                        v.push(op(if digit(f) { "·" } else { "\u{2009}" }));
                    }
                    v.push(lay(f, 401));
                }
                Row(v)
            };
            let body = if d.is_empty() {
                prod(&n, 401)
            } else {
                // Write 1/2 x rather than x/2 only when the numerator is a long function product.
                Frac(Box::new(prod(&n, 0)), Box::new(prod(&d, 0)))
            };
            if neg { wrap(310, Row(vec![op("−"), body])) } else { wrap(400, body) }
        }
        ("Power", 2) => {
            let (b, x) = (&a[0], &a[1]);
            if let Some(r) = x.as_rat() {
                if r.is_neg() {
                    let d = fraction_parts(e).2;
                    return wrap(450, Frac(Box::new(Num("1".into())), Box::new(lay(&d[0], 0))));
                }
                if r == Rat::frac(1, 2) {
                    return Sqrt(Box::new(lay(b, 0)));
                }
                if r.num().is_one() && !r.is_int() {
                    return Root(Box::new(lay(b, 0)), Box::new(num(r.den())));
                }
                if let (Some(f), true, [arg]) = (b.head_name().and_then(fname), r.is_int(), b.args()) {
                    if f != "Γ" {
                        let head = Sup(Box::new(Upright(f.into())), Box::new(lay(x, 0)));
                        return Apply(Box::new(head), Box::new(paren(lay(arg, 0))));
                    }
                }
            }
            wrap(590, Sup(Box::new(lay(b, 591)), Box::new(lay(x, 0))))
        }
        ("Sqrt", 1) => Sqrt(Box::new(lay(&a[0], 0))),
        ("Cbrt", 1) => Root(Box::new(lay(&a[0], 0)), Box::new(Num("3".into()))),
        ("Exp", 1) => Sup(Box::new(id("E")), Box::new(lay(&a[0], 0))),
        ("Abs", 1) => Fence("|", Box::new(lay(&a[0], 0)), "|"),
        ("Floor", 1) => Fence("⌊", Box::new(lay(&a[0], 0)), "⌋"),
        ("Ceiling", 1) => Fence("⌈", Box::new(lay(&a[0], 0)), "⌉"),
        // (3!)! is not 3!!
        ("Factorial", 1) => Row(vec![lay(&a[0], 611), op("!")]),
        ("Binomial", 2) => paren(Table(vec![vec![lay(&a[0], 0)], vec![lay(&a[1], 0)]])),
        ("Log", 2) => Apply(
            Box::new(Sub(Box::new(Upright("log".into())), Box::new(lay(&a[0], 0)))),
            Box::new(paren(lay(&a[1], 0))),
        ),
        ("C", 1) => Sub(Box::new(Id("c".into())), Box::new(lay(&a[0], 0))),
        ("O", 1) => Apply(Box::new(Id("O".into())), Box::new(paren(lay(&a[0], 0)))),
        ("List", _) => {
            let cols = a.first().and_then(|r| r.args_of("List")).map_or(0, |r| r.len());
            if cols > 0 && a.iter().all(|r| r.args_of("List").is_some_and(|r| r.len() == cols && r.iter().all(|x| x.head_name() != Some("Rule")))) {
                let t = a.iter().map(|r| r.args().iter().map(|x| lay(x, 0)).collect()).collect();
                return Fence("[", Box::new(Table(t)), "]");
            }
            Fence("{", Box::new(commas(a)), "}")
        }
        ("Integrate", 2..) => {
            let mut v = vec![];
            let mut tail = vec![];
            for r in &a[1..] {
                let (x, lim) = range(r);
                let (lo, hi) = lim.map_or((None, None), |(p, q)| (Some(Box::new(p)), Some(Box::new(q))));
                v.push(Big("∫", lo, hi));
                tail.insert(0, Row(vec![op("\u{2009}"), Upright("d".into()), x]));
            }
            v.push(lay(&a[0], 311));
            v.extend(tail);
            wrap(320, Row(v))
        }
        ("Sum" | "Product", 2) => {
            let (x, lim) = range(&a[1]);
            let (lo, hi) = lim.map_or((None, None), |(p, q)| {
                (Some(Box::new(Row(vec![x, op("="), p]))), Some(Box::new(q)))
            });
            wrap(320, Row(vec![Big(if name == "Sum" { "∑" } else { "∏" }, lo, hi), lay(&a[0], 311)]))
        }
        ("D", 2) => {
            let (x, n) = match a[1].args_of("List") {
                Some([x, n]) => (x.clone(), Some(n.clone())),
                _ => (a[1].clone(), None),
            };
            let d = || Upright("d".into());
            let (top, bot) = match &n {
                Some(n) => (
                    Sup(Box::new(d()), Box::new(lay(n, 0))),
                    Row(vec![d(), Sup(Box::new(lay(&x, 0)), Box::new(lay(n, 0)))]),
                ),
                None => (d(), Row(vec![d(), lay(&x, 0)])),
            };
            wrap(400, Row(vec![Frac(Box::new(top), Box::new(bot)), op("\u{2009}"), paren(lay(&a[0], 0))]))
        }
        ("Limit", 2..) => {
            let under = match a[1].args_of("Rule") {
                Some([x, p]) => Row(vec![lay(x, 0), op("→"), lay(p, 0)]),
                _ => lay(&a[1], 0),
            };
            wrap(320, Row(vec![Under("lim", Box::new(under)), op("\u{2009}"), lay(&a[0], 311)]))
        }
        ("Element", 2) if a[1].is_sym("Reals") => wrap(290, Row(vec![lay(&a[0], 291), Text(" is a real number".into())])),
        ("Element", 2) if a[1].is_sym("Integers") => wrap(290, Row(vec![lay(&a[0], 291), Text(" is a whole number".into())])),
        ("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual" | "Unequal" | "And" | "Or" | "Rule" | "Dot", 2..) => {
            let (s, p) = match name {
                "Equal" => ("=", 290),
                "Less" => ("<", 290),
                "Greater" => (">", 290),
                "LessEqual" => ("≤", 290),
                "GreaterEqual" => ("≥", 290),
                "Unequal" => ("≠", 290),
                "And" => (" and ", 220),
                "Or" => (" or ", 215),
                "Rule" => ("→", 120),
                _ => (".", 490),
            };
            let mut v = vec![];
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    v.push(if s.len() > 3 && s.starts_with(' ') { Text(s.into()) } else { op(s) });
                }
                v.push(lay(x, p + 1));
            }
            wrap(p, Row(v))
        }
        _ => {
            // y'[x] and friends
            if let Node::Fn(d, f) = h.node() {
                if let (Some([n]), [f]) = (d.args_of("Derivative"), &f[..]) {
                    let primes = n.as_i64().filter(|n| *n <= 3).map(|n| "′".repeat(n as usize));
                    let sup = primes.as_deref().map_or_else(|| paren(lay(n, 0)), op);
                    return Apply(Box::new(Sup(Box::new(lay(f, 591)), Box::new(sup))), Box::new(paren(commas(a))));
                }
            }
            let f = fname(name).map_or_else(|| lay(h, 591), |f| Upright(f.into()));
            Apply(Box::new(f), Box::new(paren(commas(a))))
        }
    }
}
/// Formulas nested deeper or larger than this are set as plain text, cut if need be: typesetting them would overflow the
/// stack or take forever, and nobody could read the result.
const DEEPEST: u32 = 250;
const LARGEST: u64 = 200_000;
const LONGEST: usize = 1 << 18;
pub fn layout(e: &Expr) -> MBox {
    if e.depth() > DEEPEST || e.size() > LARGEST { Text(e.text(LONGEST).0) } else { lay(e, 0) }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn mml(b: &MBox, o: &mut String) {
    let tag = |t: &str, kids: &[&MBox], o: &mut String| {
        *o += &format!("<{t}>");
        for k in kids {
            // Fixed-arity elements need exactly one child each.
            *o += "<mrow>";
            mml(k, o);
            *o += "</mrow>";
        }
        *o += &format!("</{t}>");
    };
    match b {
        Id(s) => *o += &format!("<mi>{}</mi>", esc(s)),
        Upright(s) => *o += &format!("<mi mathvariant=\"normal\">{}</mi>", esc(s)),
        Num(s) => *o += &format!("<mn>{}</mn>", esc(s)),
        Op(s) if s == "\u{2009}" => *o += "<mspace width=\"0.17em\"/>",
        Op(s) => *o += &format!("<mo>{}</mo>", esc(s)),
        Text(s) => *o += &format!("<mtext>{}</mtext>", esc(s).replace(' ', "\u{a0}")),
        Row(v) => {
            *o += "<mrow>";
            v.iter().for_each(|x| mml(x, o));
            *o += "</mrow>";
        }
        Frac(a, b) => tag("mfrac", &[a, b], o),
        Sup(a, b) => tag("msup", &[a, b], o),
        Sub(a, b) => tag("msub", &[a, b], o),
        Sqrt(a) => tag("msqrt", &[a], o),
        Root(a, n) => tag("mroot", &[a, n], o),
        Fence(l, x, r) => {
            *o += &format!("<mrow><mo fence=\"true\" stretchy=\"true\">{l}</mo>");
            mml(x, o);
            *o += &format!("<mo fence=\"true\" stretchy=\"true\">{r}</mo></mrow>");
        }
        Big(s, lo, hi) => {
            let t = if *s == "∫" { "msubsup" } else { "munderover" };
            match (lo, hi) {
                (Some(l), Some(h)) => {
                    *o += &format!("<{t}><mo largeop=\"true\">{s}</mo><mrow>");
                    mml(l, o);
                    *o += "</mrow><mrow>";
                    mml(h, o);
                    *o += &format!("</mrow></{t}>");
                }
                _ => *o += &format!("<mo largeop=\"true\">{s}</mo>"),
            }
        }
        Under(s, x) => {
            *o += &format!("<munder><mo movablelimits=\"false\">{s}</mo><mrow>");
            mml(x, o);
            *o += "</mrow></munder>";
        }
        Table(rows) => {
            *o += "<mtable>";
            for r in rows {
                *o += "<mtr>";
                for c in r {
                    *o += "<mtd>";
                    mml(c, o);
                    *o += "</mtd>";
                }
                *o += "</mtr>";
            }
            *o += "</mtable>";
        }
        Apply(f, x) => {
            *o += "<mrow>";
            mml(f, o);
            mml(x, o);
            *o += "</mrow>";
        }
    }
}
/// MathML markup for native browser typesetting.
pub fn to_mathml(e: &Expr) -> String {
    let mut o = String::from("<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\">");
    mml(&layout(e), &mut o);
    o + "</math>"
}

fn tex(b: &MBox, o: &mut String) {
    let g = |x: &MBox, o: &mut String| {
        o.push('{');
        tex(x, o);
        o.push('}');
    };
    match b {
        Id(s) | Num(s) => *o += &tex_chars(s),
        Upright(s) => match s.as_str() {
            "e" | "i" => *o += s,
            "π" => *o += "\\pi ",
            "d" => *o += "\\mathrm{d}",
            "sin" | "cos" | "tan" | "sec" | "csc" | "cot" | "arcsin" | "arccos" | "arctan" | "sinh" | "cosh" | "tanh"
            | "ln" | "exp" | "max" | "min" | "gcd" | "det" | "log" => *o += &format!("\\{s} "),
            _ => *o += &format!("\\operatorname{{{}}}", tex_chars(s)),
        },
        Op(s) => *o += &tex_chars(s),
        Text(s) => *o += &format!("\\text{{{}}}", s.replace(['\\', '{', '}', '$', '#', '%', '&', '_', '^', '~'], " ")),
        Row(v) => v.iter().for_each(|x| tex(x, o)),
        Frac(a, b) => {
            *o += "\\frac";
            g(a, o);
            g(b, o)
        }
        Sup(a, b) => {
            g(a, o);
            o.push('^');
            g(b, o)
        }
        Sub(a, b) => {
            g(a, o);
            o.push('_');
            g(b, o)
        }
        Sqrt(a) => {
            *o += "\\sqrt";
            g(a, o)
        }
        Root(a, n) => {
            *o += "\\sqrt[";
            tex(n, o);
            o.push(']');
            g(a, o)
        }
        Fence(l, x, r) => {
            let t = |s: &str| match s {
                "{" => "\\{".to_string(),
                "}" => "\\}".to_string(),
                "⌊" => "\\lfloor ".to_string(),
                "⌋" => "\\rfloor ".to_string(),
                "⌈" => "\\lceil ".to_string(),
                "⌉" => "\\rceil ".to_string(),
                s => s.to_string(),
            };
            *o += &format!("\\left{}", t(l));
            tex(x, o);
            *o += &format!("\\right{}", t(r));
        }
        Big(s, lo, hi) => {
            *o += match *s {
                "∫" => "\\int",
                "∑" => "\\sum",
                _ => "\\prod",
            };
            if let (Some(l), Some(h)) = (lo, hi) {
                o.push('_');
                g(l, o);
                o.push('^');
                g(h, o);
            } else {
                o.push(' ');
            }
        }
        Under(_, x) => {
            *o += "\\lim_";
            g(x, o)
        }
        Table(rows) => {
            *o += "\\begin{matrix}";
            for (i, r) in rows.iter().enumerate() {
                if i > 0 {
                    *o += "\\\\";
                }
                for (j, c) in r.iter().enumerate() {
                    if j > 0 {
                        o.push('&');
                    }
                    tex(c, o);
                }
            }
            *o += "\\end{matrix}";
        }
        Apply(f, x) => {
            tex(f, o);
            tex(x, o)
        }
    }
}
fn tex_chars(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '−' => "-".into(),
            '\u{2009}' => "\\,".into(),
            '·' => "\\cdot ".into(),
            '×' => "\\times ".into(),
            '→' => "\\to ".into(),
            '≤' => "\\le ".into(),
            '≥' => "\\ge ".into(),
            '≠' => "\\ne ".into(),
            '∞' => "\\infty ".into(),
            '′' => "'".into(),
            '°' => "^\\circ ".into(),
            'Γ' => "\\Gamma ".into(),
            'α'..='ω' => {
                const N: [&str; 25] = [
                    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda",
                    "mu", "nu", "xi", "o", "pi", "rho", "sigma", "sigma", "tau", "upsilon", "phi", "chi", "psi",
                    "omega",
                ];
                format!("\\{} ", N[c as usize - 'α' as usize])
            }
            c => c.to_string(),
        })
        .collect()
}
pub fn to_tex(e: &Expr) -> String {
    let mut o = String::new();
    tex(&layout(e), &mut o);
    o
}

#[cfg(test)]
mod tests {
    use crate::*;
    #[test]
    fn letters_with_numbers() {
        let of = |t: &str| super::to_tex(&crate::parse(t).unwrap());
        assert_eq!([of("theta1"), of("l12"), of("ptheta2"), of("px"), of("x123"), of("E1")], ["{\\theta }_{1}", "{l}_{12}", "{p}_{{\\theta }_{2}}", "\\operatorname{px}", "\\operatorname{x123}", "{E}_{1}"]);
    }
    #[test]
    fn printing() {
        let p = |s: &str| parse(s).unwrap().to_string();
        assert_eq!(p("1 - x^2 + 3 x"), "3*x - x^2 + 1");
        assert_eq!(p("a/(b c)"), "a/(b*c)");
        assert_eq!(p("(a+b)^2"), "(a + b)^2");
        assert_eq!(to_tex(&parse("Sin[x]^2/3").unwrap()), "\\frac{{\\sin }^{2}\\left(x\\right)}{3}");
        assert!(to_mathml(&parse("Integrate[x^2,{x,0,1}]").unwrap()).contains("<msubsup>"));
        // Too long, too deep or shared too often to be shown whole: cut, and said to be.
        let mut e = Expr::sym("x");
        (0..60).for_each(|_| e = Expr::list(vec![e.clone(), e.clone()]));
        let (t, cut) = e.text(1000);
        assert!(cut && t.len() <= 1003 && t.ends_with('…') && parse(&t).is_err());
        assert!(to_tex(&e).len() < 10_000_000);
        let mut e = Expr::sym("x");
        (0..5000).for_each(|_| e = Expr::fn2(sym::POWER, Expr::of(sym::PLUS, vec![Expr::from(1), e.clone()]), Expr::from(-2)));
        assert!(to_tex(&e).len() > 5000 && !e.text(1 << 20).1);
        // Printed output parses back to the same tree.
        for s in ["(3!)!", "I^(!y)", "(E < 3) > z", "(a == b) == c", "f[1.*^15]", "5.*^-324", "##2 & ", "a && (b < c)"] {
            assert_eq!(parse(&p(s)).unwrap(), parse(s).unwrap(), "{s} -> {}", p(s));
        }
        // Printed output parses back to an equivalent tree.
        for s in ["a - (b - c)", "a/b/c", "-x^2", "(-x)^2", "2^-3", "(a b)^c", "-(a+b)", "f[x]^2", "{1, {2, x}}", "a -> b && c"] {
            let once = p(s);
            assert_eq!(p(&once), once, "{s}");
        }
    }
}
