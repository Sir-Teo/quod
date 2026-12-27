//! Inputs inside an expression: `Manipulate[a^2, {a, 0, 10}]`, `DynamicModule[{a = 3}, Column[{Slider[Dynamic[a], {0, 10}],
//! Dynamic[a^2]}]]`. What such an expression is at one moment is an ordinary expression without letters that move, which the
//! engine evaluates like any other. The page and the notebook move the inputs, and nothing in here runs by itself.
use crate::code::{between, Control, Look, Range};
use crate::json::Json;
use quod_expr::{parse, Expr, Node};

/// The heads that a reader can move, when their first argument is `Dynamic[a]`.
pub const INPUTS: &[&str] = &["Slider", "VerticalSlider", "Animator", "Checkbox", "PopupMenu", "RadioButtonBar", "SetterBar", "TogglerBar", "InputField"];
const FIRST: &str = "Initialization is not supported here. Write the definitions in a line of their own before it";
const HELP: &str = "Write Manipulate[expression, {a, 0, 10}] with a range for each input";

#[derive(Clone, Debug)]
pub struct Live {
    /// In the order in which they stand there. Two may move the same letter.
    pub controls: Vec<Control>,
    /// So many of them, the first ones, have no place of their own in the body.
    pub above: usize,
    /// What each button does, as letters and their next values.
    presses: Vec<Vec<(String, Expr)>>,
    body: Expr,
    /// Are the letters known only inside of this expression?
    pub own: bool,
    /// Options that change nothing here, for a remark.
    pub idle: Vec<String>,
}
/// The letter in `Dynamic[a]`.
fn moved(e: &Expr) -> Option<&'static str> {
    match e.args_of("Dynamic")? { [n, ..] => n.as_sym().map(|s| s.name()), _ => None }
}
/// `Dynamic[a^2]`, and not `Dynamic["a"]`, which says where an input that is settled belongs.
fn is_open(e: &Expr) -> bool {
    e.args_of("Dynamic").is_some_and(|d| d.first().is_some_and(|x| x.as_str().is_none()))
}
fn is_input(e: &Expr) -> bool {
    e.head_name().is_some_and(|h| INPUTS.contains(&h)) && e.args().first().is_some_and(is_open)
}
/// The value of a number, a quotient or a product with Pi.
pub(crate) fn number(e: &Expr) -> Option<f64> {
    if let Node::Real(x) = e.node() { return Some(*x) }
    if let Some(r) = e.as_rat() { return Some(r.to_f64()) }
    match (e.head_name().unwrap_or(""), e.args()) {
        ("Times", a) => a.iter().map(number).product(),
        ("Plus", a) => a.iter().map(number).sum(),
        ("Power", [b, n]) => number(b).zip(number(n)).map(|(b, n)| b.powf(n)).filter(|x| x.is_finite()),
        ("Sqrt", [x]) => number(x).filter(|x| *x >= 0.0).map(f64::sqrt),
        _ => match e.as_sym()?.name() { "Pi" => Some(std::f64::consts::PI), "E" => Some(std::f64::consts::E), "Degree" => Some(std::f64::consts::PI / 180.0), _ => None },
    }
}
/// Whole and decimal numbers as they are typed; 1/2 is 0.5, and 2 Pi, as the end of a slider, 6.283.
fn text(e: &Expr) -> String {
    if let Some(n) = e.as_int() { return n.to_string() }
    let exact = !e.any(&mut |t| matches!(t.as_sym().map(|s| s.name()), Some("Pi" | "E" | "Degree")) || t.head_name() == Some("Sqrt"));
    match number(e) {
        Some(x) if exact => x.to_string(),
        Some(x) => format!("{x:.3}"),
        None => e.to_string(),
    }
}
/// What a settled button holds: its number, in braces.
pub fn pressed(k: &Expr) -> Option<usize> {
    match k.args_of("List")? { [k] => usize::try_from(k.as_i64()?).ok(), _ => None }
}
/// A value as somebody would type it into an input.
pub fn typed(e: &Expr) -> String {
    text(e)
}
fn words(e: &Expr) -> String {
    e.as_str().map_or_else(|| e.to_string(), String::from)
}
fn rule(e: &Expr) -> Option<(&Expr, &Expr)> {
    match e.args_of("Rule").or(e.args_of("RuleDelayed"))? { [a, b] => Some((a, b)), _ => None }
}
fn choice(name: &str, l: &Expr, value: Option<String>) -> Result<Control, String> {
    let l = l.args_of("List").filter(|l| !l.is_empty()).ok_or_else(|| format!("The choices for {name} are a list, such as {{1, 2, 3}}"))?;
    let v: Vec<String> = l.iter().map(|x| rule(x).map_or(x, |r| r.0).to_string()).collect();
    let names = if l.iter().any(|x| rule(x).is_some() || x.as_str().is_some()) { l.iter().map(|x| words(rule(x).map_or(x, |r| r.1))).collect() } else { vec![] };
    let value = value.or_else(|| v.first().cloned()).unwrap_or_default();
    let mut c = Control { name: name.into(), range: Range::Choice(v.clone()), names, ..Control::default() };
    c.put(&value).map_err(|_| format!("{name} cannot begin with {value}, because that is not among the choices"))?;
    let long: usize = if c.names.is_empty() { v.iter() } else { c.names.iter() }.map(|t| t.chars().count() + 3).sum();
    c.look = if v.len() == 2 && v.contains(&"True".to_string()) && v.contains(&"False".to_string()) { Look::Tick } else if v.len() > 9 || long > 60 { Look::Menu } else { Look::Buttons };
    if c.look == Look::Tick { c.range = Range::Choice(vec!["False".into(), "True".into()]) }
    Ok(c)
}
fn field(name: &str, value: Option<Expr>, kind: Option<&Expr>) -> Result<Control, String> {
    let texts = kind.is_some_and(|k| k.is_sym("String")) || kind.is_none() && value.as_ref().is_some_and(|v| v.as_str().is_some());
    if let Some(k) = kind.filter(|k| !["String", "Number", "Expression", "Automatic"].iter().any(|n| k.is_sym(n))) {
        return Err(format!("A field can hold a Number, a String or an Expression, and not {k}"));
    }
    let value = value.map_or(if texts { String::new() } else { "0".into() }, |v| if texts { words(&v) } else { text(&v) });
    Ok(Control { name: name.into(), value, range: if texts { Range::Text } else if kind.is_some_and(|k| k.is_sym("Number")) { Range::Number } else { Range::Formula }, look: Look::Field, ..Control::default() })
}
/// The look that `ControlType -> PopupMenu` or a last part `PopupMenu` asks for.
fn dressed(mut c: Control, look: &Expr) -> Result<Control, String> {
    let name = look.as_sym().map_or("", |s| s.name());
    c.look = match (name, &c.range) {
        ("Automatic", _) => c.look,
        ("Slider" | "Animator" | "VerticalSlider" | "Manipulator", Range::Between { .. }) => Look::Slider,
        ("SetterBar" | "RadioButtonBar" | "Setter" | "TogglerBar", Range::Choice(_)) => Look::Buttons,
        ("PopupMenu", Range::Choice(_)) => Look::Menu,
        ("Checkbox", Range::Choice(v)) if v.len() == 2 => Look::Tick,
        ("InputField", _) => return Ok(Control { look: Look::Field, range: if c.range == Range::Text { Range::Text } else { Range::Formula }, ..c }),
        ("None", _) => Look::Hidden,
        ("Locator" | "LocatorPane", _) => return Err("Points that are pulled in a picture cannot be made this way yet. Take two sliders, one for each coordinate".into()),
        _ => return Err(format!("{look} is no control that {} could have. There are Slider, PopupMenu, SetterBar, Checkbox and InputField", c.name)),
    };
    Ok(c)
}
/// `{a, 0, 10}`, `{{b, 2, "speed"}, 0, 5, 1}`, `{c, {1, 2, 3}}`, `{{d, 5}}`: one input of a Manipulate.
fn spec(s: &Expr, idle: &mut Vec<String>) -> Result<Control, String> {
    let v = s.args_of("List").ok_or(HELP)?;
    let n = v.iter().position(|x| rule(x).is_some()).unwrap_or(v.len());
    let (v, options) = v.split_at(n);
    let (name, first, label) = match v.first().ok_or(HELP)?.args_of("List") {
        Some([n]) => (n, None, None),
        Some([n, i]) => (n, Some(i), None),
        Some([n, i, l]) => (n, Some(i), Some(l)),
        Some(_) => return Err(HELP.into()),
        None => (&v[0], None, None),
    };
    let name = name.as_sym().ok_or(HELP)?.name();
    if quod_expr::is_constant(name) { return Err(format!("{name} is a built-in constant, so it can't be moved")) }
    let value = first.map(text);
    let mut c = match &v[1..] {
        [] if first.is_some() => field(name, first.cloned(), None)?,
        [k] if k.is_list() => choice(name, k, first.map(|f| f.to_string()))?,
        [k, look] if k.is_list() => dressed(choice(name, k, first.map(|f| f.to_string()))?, look)?,
        [look] if look.as_sym().is_some() => dressed(field(name, first.cloned(), None)?, look)?,
        [a, b] => between(name, value.as_deref(), &text(a), &text(b), None)?,
        [a, b, s] => between(name, value.as_deref(), &text(a), &text(b), Some(&text(s)))?,
        _ => return Err(HELP.into()),
    };
    if let Some(l) = label { c.label = words(l) }
    for (k, v) in options.iter().filter_map(rule) {
        if k.is_sym("ControlType") { c = dressed(c, v)? } else { idle.push(k.to_string()) }
    }
    Ok(c)
}
/// `Slider[Dynamic[a], {0, 10}]` and the others. `start` is what the letter has already.
fn input(e: &Expr, start: Option<&Expr>, idle: &mut Vec<String>) -> Result<Control, String> {
    let (h, a) = (e.head_name().unwrap_or(""), e.args());
    let name = moved(&a[0]).ok_or_else(|| format!("{h}[Dynamic[a], ...] moves one letter, and {} is none", a[0].args()[0]))?;
    if a[0].len() > 1 { return Err(format!("Dynamic[{name}, ...] with something to be done at each change is not supported yet; {h}[Dynamic[{name}], ...] sets {name} and nothing else")) }
    let n = a.iter().position(|x| rule(x).is_some()).unwrap_or(a.len());
    // What a field is for, for those who hear the page and do not see what stands beside it
    let hint = a[n..].iter().filter_map(rule).find(|r| h == "InputField" && r.0.is_sym("FieldHint")).map(|r| words(r.1));
    idle.extend(a[n..].iter().filter_map(rule).map(|r| r.0.to_string()).filter(|r| hint.is_none() || r != "FieldHint"));
    let rest = &a[1..n];
    let value = start.map(text);
    let how = |t: &str| format!("Write it as {h}[Dynamic[{name}]{t}]");
    let c = match (h, rest) {
        ("Slider" | "VerticalSlider" | "Animator", []) => between(name, value.as_deref(), "0", "1", None)?,
        ("Slider" | "VerticalSlider" | "Animator", [r]) => match r.args_of("List") {
            Some([a, b]) => between(name, value.as_deref(), &text(a), &text(b), None)?,
            Some([a, b, s]) => between(name, value.as_deref(), &text(a), &text(b), Some(&text(s)))?,
            _ => return Err(how(", {0, 10}")),
        },
        ("Checkbox", []) => Control { look: Look::Tick, ..choice(name, &Expr::list(vec![Expr::sym("False"), Expr::sym("True")]), start.map(|s| s.to_string()))? },
        ("Checkbox", [r]) if r.len() == 2 => Control { look: Look::Tick, ..choice(name, r, start.map(|s| s.to_string()))? },
        ("PopupMenu", [l]) => Control { look: Look::Menu, ..choice(name, l, start.map(|s| s.to_string()))? },
        ("RadioButtonBar" | "SetterBar", [l]) => Control { look: Look::Buttons, ..choice(name, l, start.map(|s| s.to_string()))? },
        ("InputField", []) => field(name, start.cloned(), None)?,
        ("InputField", [k]) => field(name, start.cloned(), Some(k))?,
        ("TogglerBar", _) => return Err("Several choices at once are not supported yet; take a Checkbox for each".into()),
        ("PopupMenu" | "RadioButtonBar" | "SetterBar", _) => return Err(how(", {1, 2, 3}")),
        ("Checkbox", _) => return Err(how("")),
        _ => return Err(how("")),
    };
    Ok(match hint { Some(label) => Control { label, ..c }, None => c })
}
/// `n = n + 1; m = 0` and `n++` as letters with their next values, in the letters as they were before the click.
fn action(e: &Expr, known: &dyn Fn(&str) -> bool) -> Result<Vec<(String, Expr)>, String> {
    let mut out: Vec<(String, Expr)> = vec![];
    let parts = e.args_of("CompoundExpression").unwrap_or(std::slice::from_ref(e));
    for p in parts.iter().filter(|p| !p.is_sym("Null")) {
        let one = |x: &Expr, h: &str, y: Expr| Expr::call(h, vec![x.clone(), y]);
        let minus = |y: &Expr| Expr::call("Times", vec![Expr::from(-1), y.clone()]);
        let (x, v) = match (p.head_name().unwrap_or(""), p.args()) {
            ("Set", [x, v]) => (x, v.clone()),
            ("Increment" | "PreIncrement", [x]) => (x, one(x, "Plus", Expr::from(1))),
            ("Decrement" | "PreDecrement", [x]) => (x, one(x, "Plus", Expr::from(-1))),
            ("AddTo", [x, y]) => (x, one(x, "Plus", y.clone())),
            ("SubtractFrom", [x, y]) => (x, one(x, "Plus", minus(y))),
            ("TimesBy", [x, y]) => (x, one(x, "Times", y.clone())),
            ("DivideBy", [x, y]) => (x, one(x, "Times", Expr::call("Power", vec![y.clone(), Expr::from(-1)]))),
            _ => return Err(format!("A button can give letters new values, as in Button[\"add\", n = n + 1], and {p} is no such thing")),
        };
        let name = x.as_sym().map(|s| s.name()).filter(|n| known(n)).ok_or_else(|| format!("This button changes {x}, which has no first value. Write DynamicModule[{{{x} = 0}}, ...] around it"))?;
        let v = out.iter().fold(v, |v, (n, w)| v.subst_raw(&Expr::sym(n), w));
        match out.iter_mut().find(|o| o.0 == name) { Some(o) => o.1 = v, None => out.push((name.into(), v)) }
    }
    Ok(out)
}

/// The inputs of `e`, or nothing if it has none that could be moved.
pub fn live(e: &Expr) -> Option<Result<Live, String>> {
    let h = e.head_name().unwrap_or("");
    match h {
        "Manipulate" | "Animate" => Some(manipulate(e)),
        "DynamicModule" => Some(module(e)),
        "Set" | "SetDelayed" | "Hold" | "HoldForm" | "HoldComplete" | "Function" | "Module" | "Block" | "With" | "CompoundExpression" => None,
        // Things in braces stand below each other
        _ => e.any(&mut |t| is_open(t)).then(|| make(if h == "List" { Expr::call("Column", vec![e.clone()]) } else { e.clone() }, vec![], false, vec![])),
    }
}
fn manipulate(e: &Expr) -> Result<Live, String> {
    let mut idle = vec![];
    let (rules, a): (Vec<&Expr>, Vec<&Expr>) = e.args().iter().partition(|x| rule(x).is_some());
    let [body, specs @ ..] = &a[..] else { return Err(HELP.into()) };
    // Between the inputs may stand a line or a heading
    let specs: Vec<&&Expr> = specs.iter().filter(|s| !(s.is_sym("Delimiter") || s.as_str().is_some() || s.head_name() == Some("Style"))).collect();
    if specs.is_empty() { return Err(HELP.into()) }
    let controls = specs.into_iter().map(|s| spec(s, &mut idle)).collect::<Result<Vec<_>, _>>()?;
    if let Some(k) = (1..controls.len()).find(|k| controls[..*k].iter().any(|c| c.name == controls[*k].name)) {
        return Err(format!("There are two inputs for {}", controls[k].name));
    }
    if body.any(&mut |t| matches!(t.head_name(), Some("Manipulate" | "Animate" | "DynamicModule"))) {
        return Err("One Manipulate inside another is not supported. Put all inputs into one: Manipulate[a + b, {a, 0, 5}, {b, 0, 5}]".into());
    }
    idle.extend(rules.into_iter().filter_map(rule).map(|r| r.0.to_string()));
    if e.args().iter().filter_map(rule).any(|r| r.0.is_sym("Initialization")) {
        return Err(FIRST.into());
    }
    let mut l = make((*body).clone(), controls.iter().map(|c| (c.name.clone(), None)).collect(), true, idle)?;
    l.above = controls.len();
    l.controls.splice(0..0, controls);
    Ok(l)
}
fn module(e: &Expr) -> Result<Live, String> {
    const HOW: &str = "Write DynamicModule[{a = 3}, expression] with a first value for each letter";
    let (rules, a): (Vec<&Expr>, Vec<&Expr>) = e.args().iter().partition(|x| rule(x).is_some());
    let [vars, body] = &a[..] else { return Err(HOW.into()) };
    let letters = vars.args_of("List").ok_or(HOW)?.iter().map(|v| match v.args_of("Set") {
        Some([n, x]) => n.as_sym().map(|n| (n.name().to_string(), Some(x.clone()))),
        _ => v.as_sym().map(|n| (n.name().to_string(), None)),
    }).collect::<Option<Vec<_>>>().ok_or(HOW)?;
    if body.any(&mut |t| matches!(t.head_name(), Some("Manipulate" | "Animate" | "DynamicModule"))) {
        return Err("One DynamicModule or Manipulate inside another is not supported yet. Put all letters into the outer one".into());
    }
    if e.args().iter().filter_map(rule).any(|r| r.0.is_sym("Initialization")) {
        return Err(FIRST.into());
    }
    let mut l = make((*body).clone(), letters.clone(), true, rules.into_iter().filter_map(rule).map(|r| r.0.to_string()).collect())?;
    for (n, x) in letters.iter().filter(|(n, _)| !l.controls.iter().any(|c| c.name == *n)).collect::<Vec<_>>() {
        let x = x.as_ref().ok_or_else(|| format!("Give {n} a first value: DynamicModule[{{{n} = 0}}, ...]"))?;
        let c = field(n, Some(x.clone()), None)?;
        l.controls.push(Control { look: Look::Hidden, ..c });
    }
    Ok(l)
}
/// Collect the inputs and buttons of a body whose letters begin with `start`.
fn make(body: Expr, start: Vec<(String, Option<Expr>)>, own: bool, mut idle: Vec<String>) -> Result<Live, String> {
    let mut controls: Vec<Control> = vec![];
    let mut wrong = None;
    body.any(&mut |t| {
        if is_input(t) && wrong.is_none() {
            let name = moved(&t.args()[0]);
            let first = start.iter().find(|s| Some(s.0.as_str()) == name).and_then(|s| s.1.clone());
            match input(t, first.as_ref(), &mut idle) {
                Ok(mut c) => {
                    // The first input of a letter settles where it begins
                    if let Some(b) = controls.iter().find(|b| b.name == c.name) { if let Err(m) = c.put(&b.value.clone()) { wrong = Some(m) } }
                    controls.push(c)
                }
                Err(m) => wrong = Some(m),
            }
        }
        wrong.is_some()
    });
    if let Some(m) = wrong { return Err(m) }
    let known = |n: &str| start.iter().any(|s| s.0 == n) || controls.iter().any(|c| c.name == n);
    let (mut presses, mut wrong) = (vec![], None);
    let body = body.rebuild_with(&|_| None, &mut |t| match t.args_of("Button") {
        Some([_, k]) if pressed(k).is_some() => t,
        Some([label, act, ..]) if wrong.is_none() => match action(act, &known) {
            Ok(v) => { presses.push(v); Expr::call("Button", vec![label.clone(), Expr::list(vec![Expr::from(presses.len() as i64 - 1)])]) }
            Err(m) => { wrong = Some(m); t }
        },
        _ => t,
    });
    if let Some(m) = wrong { return Err(m) }
    idle.sort();
    idle.dedup();
    Ok(Live { controls, above: 0, presses, body, own, idle })
}
/// An input as the page and the notebook draw it.
pub fn json(c: &Control) -> Json {
    let mut v = vec![("name", Json::s(&c.name)), ("value", Json::s(&c.value)), ("look", Json::s(c.look.name()))];
    if !c.label.is_empty() { v.push(("label", Json::s(&c.label))) }
    match &c.range {
        Range::Between { from, to, step } => v.extend([("from", Json::s(from)), ("to", Json::s(to)), ("step", Json::s(step))]),
        Range::Choice(l) => {
            v.push(("choices", Json::list(l)));
            if !c.names.is_empty() { v.push(("names", Json::list(&c.names))) }
        }
        Range::Formula | Range::Number | Range::Text => {}
    }
    Json::obj(v)
}
impl Live {
    /// Every letter once, with its value.
    pub fn letters(&self) -> Result<Vec<(String, Expr)>, String> {
        let mut v: Vec<(String, Expr)> = vec![];
        for c in &self.controls {
            if !v.iter().any(|l| l.0 == c.name) { v.push((c.name.clone(), c.exact()?)) }
        }
        Ok(v)
    }
    /// Were decimals chosen? Then results are wanted as decimals too.
    pub fn decimal(&self) -> bool {
        self.controls.iter().any(|c| c.value.contains('.') || matches!(&c.range, Range::Between { step, .. } if step.contains('.')))
    }
    /// A letter gets a new value, in all inputs that move it.
    pub fn put(&mut self, name: &str, value: &str) -> Result<(), String> {
        let mut found = false;
        for c in self.controls.iter_mut().filter(|c| c.name == name) {
            c.put(value)?;
            found = true;
        }
        if found { Ok(()) } else { Err(format!("There is no input {name}")) }
    }
    /// What it is now: the letters have their values, and the inputs say theirs. This is what the engine evaluates.
    pub fn now(&self) -> Result<Expr, String> {
        let letters = self.letters()?;
        Ok(settled(&self.body, &letters, &self.controls))
    }
    /// The next values after button `k`, as a list in the order of [`Live::letters`] for the engine to evaluate.
    pub fn pressed(&self, k: usize) -> Result<Expr, String> {
        let (now, next) = (self.letters()?, self.presses.get(k).ok_or("There is no such button")?);
        Ok(Expr::list(now.iter().map(|(n, v)| next.iter().find(|x| x.0 == *n).map_or(v.clone(), |x| settled(&x.1, &now, &[]))).collect()))
    }
    /// What is written on the buttons.
    pub fn buttons(&self) -> Vec<String> {
        let mut v = vec![];
        self.body.any(&mut |t| {
            if let Some([l, k]) = t.args_of("Button") { if pressed(k).is_some() { v.push(words(l)) } }
            false
        });
        v
    }
    /// Take over what the engine made of [`Live::pressed`]. An input stops at the end of its range.
    pub fn take(&mut self, values: &Expr) -> Result<(), String> {
        let names: Vec<String> = self.letters()?.into_iter().map(|l| l.0).collect();
        let v = values.args_of("List").filter(|v| v.len() == names.len()).ok_or("The button gave no values")?;
        for (n, x) in names.iter().zip(v) {
            for c in self.controls.iter_mut().filter(|c| c.name == *n) {
                let t = match &c.range {
                    Range::Between { from, to, .. } => match (number(x), number(&parse(from).unwrap_or_default()), number(&parse(to).unwrap_or_default())) {
                        (Some(v), Some(a), _) if v <= a => from.clone(),
                        (Some(v), _, Some(b)) if v >= b => to.clone(),
                        _ => text(x),
                    },
                    Range::Text => words(x),
                    _ => x.to_string(),
                };
                c.put(&t)?;
            }
        }
        Ok(())
    }
}
/// `Slider[Dynamic[a], ...]` becomes `Slider[Dynamic["a"], "3 (0 to 10)"]`, which the drawing of layouts leaves a place for.
fn settled(e: &Expr, letters: &[(String, Expr)], inputs: &[Control]) -> Expr {
    if let Some(s) = e.as_sym() {
        return letters.iter().find(|l| l.0 == s.name()).map_or(e.clone(), |l| l.1.clone());
    }
    let go = |v: &[Expr]| v.iter().map(|x| settled(x, letters, inputs)).collect::<Vec<_>>();
    match e.node() {
        Node::Fn(..) if is_input(e) => {
            let name = moved(&e.args()[0]).unwrap_or("");
            let told = input(e, None, &mut vec![]).ok().zip(letters.iter().find(|l| l.0 == name)).map(|(c, l)| Control { value: inputs.iter().find(|c| c.name == name).map_or_else(|| text(&l.1), |c| c.value.clone()), ..c }.told());
            Expr::call(e.head_name().unwrap_or(""), vec![Expr::call("Dynamic", vec![Expr::str(name)]), Expr::str(told.unwrap_or_default())])
        }
        Node::Fn(h, a) => match (h.as_sym().map(|s| s.name()), &a[..]) {
            (Some("Dynamic"), [x, ..]) if x.as_str().is_none() => settled(x, letters, inputs),
            _ => Expr::apply(settled(h, letters, inputs), go(a)),
        },
        _ => e.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(s: &str) -> Result<Live, String> {
        live(&parse(s).unwrap()).unwrap_or_else(|| panic!("nothing to move in {s}"))
    }
    #[test]
    fn manipulate_forms() {
        let l = of("Manipulate[Plot[Sin[a x], {x, 0, 1}], {a, 1, 5}, {{b, 2, \"speed\"}, 0, 5, 1/2}, {c, {u, v}}, {d, 0, 2 Pi}, TrackedSymbols -> All]").unwrap();
        let v: Vec<_> = l.controls.iter().map(|c| (c.said(), c.value.as_str(), c.look)).collect();
        assert_eq!(v, [("a", "1", Look::Slider), ("speed", "2", Look::Slider), ("c", "u", Look::Buttons), ("d", "0", Look::Slider)]);
        assert_eq!(l.now().unwrap().to_string(), "Plot[Sin[1*x], {x, 0, 1}]".replace("1*x", &parse("1 x").unwrap().to_string()));
        assert_eq!(l.idle, ["TrackedSymbols"]);
        assert!(matches!(&l.controls[3].range, Range::Between { to, .. } if to == "6.283"));
        for s in ["Manipulate[x]", "Manipulate[]", "Manipulate[x, {a, b, c}]", "Manipulate[x, {Pi, 0, 1}]", "Manipulate[x, {a, 0, 1}, {a, 0, 2}]", "Manipulate[Manipulate[a, {a, 0, 1}], {b, 0, 1}]", "Manipulate[a, {{a, 9}, 0, 1}]", "Manipulate[a, {{a, {0, 0}}, Locator}]"] {
            assert!(of(s).is_err(), "{s}");
        }
        assert_eq!(of("Manipulate[a, {a, {True, False}}]").unwrap().controls[0].look, Look::Tick);
        assert_eq!(of("Manipulate[a, {a, {1 -> \"one\", 2 -> \"two\"}, PopupMenu}]").unwrap().controls[0].names, ["one", "two"]);
    }
    #[test]
    fn a_module_moves() {
        let mut l = of("DynamicModule[{a = 3, n = 0}, Column[{Slider[Dynamic[a], {0, 10}], InputField[Dynamic[a]], Button[\"more\", n++; a = a + n], Dynamic[a^2]}]]").unwrap();
        assert_eq!(l.controls.iter().map(|c| c.look).collect::<Vec<_>>(), [Look::Slider, Look::Field, Look::Hidden]);
        assert_eq!(l.now().unwrap().to_string(), "Column[{Slider[Dynamic[\"a\"], \"3 (0 to 10)\"], InputField[Dynamic[\"a\"], \"3\"], Button[\"more\", {0}], 3^2}]");
        // Settled once, it has nothing left to move
        assert!(live(&l.now().unwrap()).is_none());
        l.put("a", "4.5").unwrap();
        assert_eq!(l.pressed(0).unwrap().to_string(), "{45/10 + (0 + 1), 0 + 1}");
        l.take(&parse("{11/2, 1}").unwrap()).unwrap();
        assert_eq!(l.letters().unwrap().iter().map(|l| l.1.to_string()).collect::<Vec<_>>(), ["55/10", "1"]);
        l.take(&parse("{99, 1}").unwrap()).unwrap();
        assert_eq!(l.controls[0].value, "10");
        assert!(l.put("a", "11").is_err() && l.put("z", "1").is_err() && l.pressed(7).is_err());
    }
    #[test]
    fn what_is_refused() {
        for (s, why) in [
            ("DynamicModule[{a}, a]", "first value"), ("DynamicModule[{a = 1}, Button[\"x\", b = 1]]", "changes b"), ("Column[{Slider[Dynamic[a], {0, 1}], Button[\"x\", Print[1]]}]", "no such thing"),
            ("DynamicModule[{a = 5}, Slider[Dynamic[a], {0, 1}]]", "outside"), ("Slider[Dynamic[a + 1], {0, 1}]", "is none"), ("Slider[Dynamic[a, f], {0, 1}]", "not supported yet"), ("DynamicModule[3, a]", "first value"), ("Manipulate[f[a], {a, 0, 1}, Initialization :> (f[x_] := x)]", "line of their own"),
        ] {
            assert!(of(s).unwrap_err().contains(why), "{s}: {}", of(s).unwrap_err());
        }
        for s in ["Dynamic[\"a\"]", "Slider[0.5]", "f[x_] := Slider[Dynamic[x], {0, 1}]", "a + 1"] { assert!(live(&parse(s).unwrap()).is_none(), "{s}") }
    }
}
