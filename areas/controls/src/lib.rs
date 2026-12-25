//! Sliders, menus, fields, buttons and what follows them: a result that changes while somebody moves something.
//!
//! Typical questions: a slider for a from 0 to 10 | a sin(x) with a slider for a from 1 to 5 | animate sin(x + t) for t from 0
//! to 6 | dropdown menu of red, green, blue | progress bar 30 % | tip calculator | percentage calculator | click counter
//! Truth: a list of what somebody does, and the values that must come out, counted by hand or in Python (ControlReplay): the
//! same way that the page goes, without a screen. How it looks and the keys are tested in a browser by scripts/check-web.js
//! Traps: nothing moves before somebody moves it, and nothing runs when a file is opened; a letter that a button changes needs
//! a first value; a value outside of its range is refused, not cut; an option that changes nothing here is named
//! Later: points that are pulled in a picture, sliders in two directions, several choices at once, clocks
#![forbid(unsafe_code)]
use quod_area::document::live::{self, Live};
use quod_area::layout::{self, address, Boxes};
use quod_area::{say, Area, Basis::Exact, Cx, Entry, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

const TOLD: &str = "the events and values were followed by hand; the engine does the arithmetic";
const SUMS: &str = "the formulas were worked again in Python with fractions";

type B = Result<Boxes, String>;
fn how(e: &Expr, usage: &str) -> String {
    format!("Write it as {usage}. {} needs that", e.head_name().unwrap_or("This"))
}
fn of(e: &Expr) -> Boxes {
    Boxes::Of(e.clone())
}
/// The place that is left for an input, or the input as it begins.
fn input(e: &Expr) -> B {
    if let [d, t] = e.args() {
        if let (Some([n]), Some(t)) = (d.args_of("Dynamic"), t.as_str()) {
            if let Some(n) = n.as_str() { return Ok(Boxes::Input(n.into(), n.into(), t.into())) }
        }
    }
    let usage = match e.head_name().unwrap_or("") {
        "Checkbox" => "Checkbox[Dynamic[a]]",
        "PopupMenu" => "PopupMenu[Dynamic[a], {1, 2, 3}]",
        "RadioButtonBar" => "RadioButtonBar[Dynamic[a], {1, 2, 3}]",
        "SetterBar" => "SetterBar[Dynamic[a], {1, 2, 3}]",
        "InputField" => "InputField[Dynamic[a], Number]",
        "Animator" => "Animator[Dynamic[a], {0, 10}]",
        "VerticalSlider" => "VerticalSlider[Dynamic[a], {0, 10}]",
        _ => "Slider[Dynamic[a], {0, 10}]",
    };
    let l = live::live(e).ok_or_else(|| how(e, usage))??;
    l.controls.first().map(|c| Boxes::Input(c.name.clone(), c.said().into(), c.told())).ok_or_else(|| how(e, usage))
}
fn whole(e: &Expr) -> B {
    live::live(e).ok_or("There is nothing in it that moves")??;
    // The page draws it by itself; this is what stands there if it is a part of something else
    Ok(Boxes::Text(format!("{} moves only where it stands alone, and not inside of something else yet", e.head_name().unwrap_or("This"))))
}
fn dynamic(e: &Expr) -> B {
    match layout::options(e).0.as_slice() { [x] => Ok(of(x)), _ => Err(how(e, "Dynamic[a^2]")) }
}
fn button(e: &Expr) -> B {
    match e.args() {
        [l, k] if k.args_of("Press").is_some() => Ok(Boxes::Press(k.args()[0].as_i64().and_then(|k| usize::try_from(k).ok()), Box::new(of(l)))),
        [_, _, ..] => Err("A button changes a letter that has a first value: DynamicModule[{n = 0}, Column[{Button[\"more\", n = n + 1], Dynamic[n]}]]".into()),
        _ => Err(how(e, "Button[\"more\", n = n + 1]")),
    }
}
fn bar(e: &Expr) -> B {
    let usage = "ProgressIndicator[0.3], or ProgressIndicator[30, {0, 100}]";
    let number = |e: &Expr| e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64())).filter(|x| x.is_finite());
    let (x, a, b) = match layout::options(e).0.as_slice() {
        [x] => (number(x), Some(0.0), Some(1.0)),
        [x, r] if r.is_list() && r.len() == 2 => (number(x), number(&r.args()[0]), number(&r.args()[1])),
        _ => return Err(how(e, usage)),
    };
    let (Some(x), Some(a), Some(b)) = (x, a, b) else { return Err(how(e, usage)) };
    if a >= b { return Err("The range of a progress bar goes from a smaller number to a larger one".into()) }
    if !(a..=b).contains(&x) { return Err(format!("{x} is outside of the range from {a} to {b}")) }
    Ok(Boxes::Bar((x - a) / (b - a)))
}
/// `{"one" -> x, "two" -> y}`, or values that are numbered.
fn tabs(e: &Expr) -> B {
    let usage = "TabView[{\"first\" -> 1, \"second\" -> 2}]";
    let (a, o) = layout::options(e);
    if let Some((k, _)) = o.first() { return Err(format!("The option {k} of TabView is not supported yet")) }
    let [l] = &a[..] else { return Err(how(e, usage)) };
    let l = l.args_of("List").filter(|l| !l.is_empty()).ok_or_else(|| how(e, usage))?;
    Ok(Boxes::Folds(l.iter().enumerate().map(|(k, x)| match x.args_of("Rule") { Some([t, x]) => (of(t), of(x)), _ => (Boxes::Text((k + 1).to_string()), of(x)) }).collect(), Some(0)))
}
fn opener(e: &Expr) -> B {
    let usage = "OpenerView[{\"title\", what stands under it}], with True behind it to begin open";
    let (l, open) = match e.args() { [l] => (l, false), [l, o] if o.is_sym("True") || o.is_sym("False") => (l, o.is_sym("True")), _ => return Err(how(e, usage)) };
    match l.args_of("List") { Some([t, x]) => Ok(Boxes::Folds(vec![(of(t), of(x))], open.then_some(0))), _ => Err(how(e, usage)) }
}
fn link(e: &Expr) -> B {
    let (t, a) = match layout::options(e).0.as_slice() { [a] => (a.clone(), a.clone()), [t, a] => (t.clone(), a.clone()), _ => return Err(how(e, "Hyperlink[\"text\", \"https://example.com\"]")) };
    match a.as_str() {
        Some(a) if address(a) => Ok(Boxes::Link(Box::new(Boxes::Of(t)), a.into())),
        _ => Err("A link leads to an address that begins with https://, http:// or mailto:".into()),
    }
}
macro_rules! laid {
    ($name:literal, $usage:literal, $f:ident, $($s:literal),+) => { Entry::layout($name, $usage, |e| $f(e).ok()).why(|e| $f(e).err()).held().samples(&[$(($s, $s)),+]) };
}
/// The same for what is worked out before it is shown.
macro_rules! shown {
    ($name:literal, $usage:literal, $f:ident, $($s:literal),+) => { Entry::layout($name, $usage, |e| $f(e).ok()).why(|e| $f(e).err()).samples(&[$(($s, $s)),+]) };
}

fn wrong<T>(cx: &mut Cx, r: Result<T, String>) -> R<T> {
    r.or_else(|m| cx.refuse(No::Input, say!("{m}", m)))
}
/// `ControlReplay[Manipulate[a^2, {a, 0, 5}], {a -> 3}]`: the values at the beginning and after each event.
fn replay(cx: &mut Cx, a: &[Expr]) -> R {
    // The name of a form stands for the form, and so does what makes one
    let view = if a[0].as_sym().is_some() || live::live(&a[0]).is_none() { cx.value(&a[0])? } else { a[0].clone() };
    let Some(l) = live::live(&view) else { return cx.refuse(No::Input, "There is nothing in it that moves. An example: ControlReplay[Manipulate[a^2, {a, 0, 5}], {a -> 3}]") };
    let mut l: Live = wrong(cx, l)?;
    let Some(events) = a[1].args_of("List") else { return cx.refuse(No::Input, "What happens is a list, such as {a -> 3, \"more\"}, with the names of buttons in quotes") };
    let mut out = vec![];
    let now = wrong(cx, l.now())?;
    out.push(cx.value(&now)?);
    for e in events {
        cx.spend(1000)?;
        match (e.args_of("Rule"), e.as_str()) {
            (Some([n, v]), _) => {
                let n = n.as_str().map_or_else(|| n.to_string(), String::from);
                let v = cx.value(v)?;
                wrong(cx, l.put(&n, &v.as_str().map_or_else(|| live::typed(&v), String::from)))?
            }
            (_, Some(b)) => {
                let Some(k) = l.buttons().iter().position(|x| x == b) else { return cx.refuse(No::Input, say!("There is no button {b} in it", b)) };
                let next = wrong(cx, l.pressed(k))?;
                let next = cx.value(&next)?;
                wrong(cx, l.take(&next))?
            }
            _ => return cx.refuse(No::Input, "An event is a -> 3, or the name of a button in quotes"),
        }
        let now = wrong(cx, l.now())?;
        out.push(cx.value(&now)?);
    }
    Ok(Out::Eval(Expr::list(out)))
}
fn ends(cx: &mut Cx, a: &Expr, b: &Expr) -> R<()> {
    if cx.decide(&Expr::call("Less", vec![a.clone(), b.clone()])) == Some(true) { Ok(()) } else { cx.refuse(No::Input, say!("A slider goes from a smaller number to a larger one, and not from {a} to {b}", a, b)) }
}
/// A formula with a slider for one letter: a value if nothing else is free in it, a graph if one letter is.
fn slid(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, n) = (&a[0], &a[1]);
    ends(cx, &a[2], &a[3])?;
    if !f.any(&mut |t| t == n) { return cx.refuse(No::Input, say!("There is no {n} in {f}", n, f)) }
    let rest: Vec<Expr> = f.variables().into_iter().map(Expr::from).filter(|v| v != n).collect();
    let body = match &rest[..] {
        [] => f.clone(),
        [x] => {
            cx.note(say!("The graph goes from {x} = -10 to 10", x));
            Expr::call("Plot", vec![f.clone(), Expr::list(vec![x.clone(), Expr::from(-10), Expr::from(10)])])
        }
        _ => return cx.refuse(No::Input, say!("There are {k} other letters in {f}. Give each a slider: Manipulate[..., {{a, 0, 5}}, {{b, 0, 5}}]", k = rest.len(), f)),
    };
    Ok(Out::Done(Expr::call("Manipulate", vec![body, Expr::list(vec![n.clone(), a[2].clone(), a[3].clone()])])))
}
/// `DynamicModule[{a = first}, Column[{input, Dynamic[a]}]]`
fn alone(first: Expr, input: impl Fn(Expr) -> Expr) -> R {
    let (a, d) = (Expr::sym("a"), Expr::call("Dynamic", vec![Expr::sym("a")]));
    Ok(Out::Done(Expr::call("DynamicModule", vec![Expr::list(vec![Expr::call("Set", vec![a, first])]), Expr::call("Column", vec![Expr::list(vec![input(d.clone()), d])])])))
}
fn slider(cx: &mut Cx, a: &[Expr]) -> R {
    ends(cx, &a[0], &a[1])?;
    let mut r = vec![a[0].clone(), a[1].clone()];
    if !a[2].is_sym("Automatic") {
        if matches!((a[0].as_rat(), a[1].as_rat(), a[2].as_rat()), (Some(from), Some(to), Some(step)) if from.to_f64() + step.to_f64() > to.to_f64()) { return cx.refuse(No::Input, say!("A step of {s} is longer than the way from {a} to {b}", s = a[2], a = a[0], b = a[1])) }
        r.push(a[2].clone())
    }
    alone(a[0].clone(), |d| Expr::call("Slider", vec![d, Expr::list(r.clone())]))
}
fn menu(_: &mut Cx, a: &[Expr]) -> R {
    alone(a[0].args()[0].clone(), |d| Expr::call("PopupMenu", vec![d, a[0].clone()]))
}
fn buttons(_: &mut Cx, a: &[Expr]) -> R {
    alone(a[0].args()[0].clone(), |d| Expr::call("RadioButtonBar", vec![d, a[0].clone()]))
}
fn progress(cx: &mut Cx, a: &[Expr]) -> R {
    let part = Expr::call("Divide", vec![a[0].clone(), a[1].clone()]);
    if cx.decide(&Expr::call("Greater", vec![a[1].clone(), Expr::from(0)])) != Some(true) { return cx.refuse(No::Input, "The whole must be more than 0") }
    let part = cx.value(&part)?;
    match bar(&Expr::call("ProgressIndicator", vec![part.clone()])) {
        Ok(_) => Ok(Out::Done(Expr::call("ProgressIndicator", vec![part]))),
        Err(_) => cx.refuse(No::Input, say!("{x} of {y} is not between nothing and all", x = a[0], y = a[1])),
    }
}
/// `red, green and blue`: two to thirty things with a comma or an `or` between them.
fn read_choices(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('{').trim_end_matches('}');
    let v: Vec<&str> = t.split(',').flat_map(|p| p.split(" or ")).flat_map(|p| p.split(" and ")).map(|p| p.trim().trim_start_matches("or ").trim_start_matches("and ").trim_matches('"').trim()).filter(|p| !p.is_empty()).collect();
    if !(2..=30).contains(&v.len()) || v.iter().any(|p| p.len() > 40 || p.contains(['[', ']', '{', '}', '=', '"'])) { return None }
    let number = |p: &str| quod_expr::parse(p).ok().filter(|e| e.is_number());
    let numbers: Option<Vec<Expr>> = v.iter().map(|p| number(p)).collect();
    let v = numbers.unwrap_or_else(|| v.iter().map(|p| Expr::str(*p)).collect());
    v.iter().enumerate().all(|(k, x)| !v[..k].contains(x)).then(|| Expr::list(v))
}
/// The units of the form for lengths, with their names.
const LENGTHS: &[(&str, &str)] = &[("mm", "millimeter|millimeters|millimetre|millimetres"), ("cm", "centimeter|centimeters|centimetre|centimetres|cms"), ("m", "meter|meters|metre|metres"),
    ("km", "kilometer|kilometers|kilometre|kilometres|kms"), ("in", "inch|inches"), ("ft", "foot|feet"), ("yd", "yard|yards"), ("mi", "mile|miles")];
fn positive(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r.to_f64() > 0.0)
}
fn is_choices(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() > 1 && l.iter().all(|x| x.is_number() || x.as_str().is_some()))
}
fn read_address(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"');
    if address(t) { return Some(Expr::str(t)) }
    let host = t.split('/').next()?;
    (t.starts_with("www.") && host.len() > 6 && address(&format!("https://{t}"))).then(|| Expr::str(format!("https://{t}")))
}

macro_rules! sort { () => { "(calculator|calc|tool|form|widget)" } }
pub const AREA: Area = Area::new("controls", "Sliders and buttons", &[
    // ---------- whole things that move ----------
    laid!("Manipulate", "a result that follows its inputs: a slider for a range, a menu or buttons for a list, a box to tick for True and False", whole, "Manipulate[a^2, {a, 0, 10}]", "Manipulate[Plot[Sin[a x], {x, 0, 6}], {a, 1, 3}]", "Manipulate[a + b, {{a, 2, \"first\"}, 0, 5, 1}, {b, {1, 2, 3}}]")
        .examples(&[("ControlReplay[Manipulate[Expand[(x + a)^2], {a, 0, 5, 1}], {a -> 3}]", "{x^2, x^2 + 6 x + 9}")]),
    laid!("Animate", "the same as Manipulate, for one letter that runs by itself after its play button is pressed", whole, "Animate[Plot[Sin[x + t], {x, 0, 10}], {t, 0, 6}]"),
    laid!("DynamicModule", "letters with their first values, and the inputs, buttons and results that go with them", whole, "DynamicModule[{a = 3}, Column[{Slider[Dynamic[a], {0, 10}], Dynamic[a^2]}]]", "DynamicModule[{n = 0}, Column[{Button[\"more\", n = n + 1], Dynamic[n]}]]")
        .examples(&[("ControlReplay[DynamicModule[{n = 0}, Row[{Button[\"more\", n = n + 1], Dynamic[n]}]], {\"more\"}]", "{Row[{Button[\"more\", Press[0]], 0}], Row[{Button[\"more\", Press[0]], 1}]}")]),
    laid!("Dynamic", "a result that is worked out again when a letter in it moves; inside of an input it names the letter that the input moves", dynamic, "Dynamic[a^2]"),
    Entry::run("ControlReplay[view: Held, events: Held] -> List", "what is shown at the beginning and after each thing somebody does: a -> 3 moves an input, and the name of a button in quotes presses it", Exact, replay).cite(TOLD)
        .examples(&[
            ("ControlReplay[Manipulate[a^2, {a, 0, 5}], {a -> 3, a -> 1/2}]", "{0, 9, 1/4}"),
            ("ControlReplay[DynamicModule[{n = 0}, Dynamic[n] + Hold[Button[\"more\", n = n + 1]]], {}]", "{Hold[Button[\"more\", Press[0]]]}"),
            ("ControlReplay[Manipulate[If[b, a, -a], {a, 1, 5, 1}, {b, {True, False}}], {b -> False, a -> 4}]", "{1, -1, -4}"),
            ("ControlReplay[Manipulate[StringLength[t], {{t, \"ab\"}}], {t -> \"abcd\"}]", "{2, 4}"),
            ("ControlReplay[Manipulate[a, {a, 0, 5}], {a -> 9}]", "refused outside"),
            ("ControlReplay[Manipulate[a, {a, 0, 5}], {b -> 1}]", "refused no input b"),
            ("ControlReplay[Manipulate[a, {a, 0, 5}], {\"go\"}]", "refused no button"),
            ("ControlReplay[a + 1, {}]", "refused nothing in it that moves"),
            ("ControlReplay[DynamicModule[{a}, Dynamic[a]], {}]", "refused first value"),
        ]),
    // ---------- inputs ----------
    laid!("Slider", "a slider that moves a letter through a range: from, to and perhaps a step", input, "Slider[Dynamic[a], {0, 10}]", "Slider[Dynamic[a], {0, 1, 1/10}]", "Slider[Dynamic[a]]"),
    laid!("VerticalSlider", "the same as Slider; it is drawn lying, because that is easier to use on a small screen", input, "VerticalSlider[Dynamic[a], {0, 10}]"),
    laid!("Animator", "a slider with a button that lets it run", input, "Animator[Dynamic[a], {0, 10}]"),
    laid!("Checkbox", "a box to tick: the letter is True or False", input, "Checkbox[Dynamic[a]]"),
    laid!("PopupMenu", "a menu to choose one value from; 1 -> \"one\" shows a value under another name", input, "PopupMenu[Dynamic[a], {1, 2, 3}]", "PopupMenu[Dynamic[a], {1 -> \"one\", 2 -> \"two\"}]"),
    laid!("RadioButtonBar", "a row of choices, of which one is taken", input, "RadioButtonBar[Dynamic[a], {1, 2, 3}]"),
    laid!("SetterBar", "a row of buttons, of which one is pressed", input, "SetterBar[Dynamic[a], {\"red\", \"blue\"}]"),
    laid!("InputField", "a field to type into: a Number, a String, or any Expression", input, "InputField[Dynamic[a]]", "InputField[Dynamic[a], Number]", "InputField[Dynamic[a], String]"),
    laid!("Button", "a button that gives letters new values: n = n + 1, n++, n += 2, or several with ; between them", button, "Button[\"more\", Press[0]]"),
    // ---------- what shows something ----------
    shown!("ProgressIndicator", "a bar that shows how much is done, from 0 to 1 or in a range", bar, "ProgressIndicator[0.3]", "ProgressIndicator[30, {0, 100}]"),
    shown!("TabView", "several things under titles, of which one is open", tabs, "TabView[{\"first\" -> 1, \"second\" -> 2}]", "TabView[{1, 2}]"),
    shown!("OpenerView", "a title that opens what stands under it", opener, "OpenerView[{\"more\", 1}]", "OpenerView[{\"more\", 1}, True]"),
    shown!("Hyperlink", "a text that opens an address", link, "Hyperlink[\"https://example.com\"]", "Hyperlink[\"example\", \"https://example.com\"]"),
    Entry::run("PaneSelector[cases: List, key: Any, otherwise: Any = \"\"] -> Any", "the one of several things that belongs to a value, or the last one if none does", Exact, |cx, a| {
        let Some(v) = a[0].args_of("List").filter(|l| l.iter().all(|x| x.args_of("Rule").is_some_and(|r| r.len() == 2))) else { return cx.refuse(No::Input, "Write it as PaneSelector[{1 -> \"one\", 2 -> \"two\"}, 1]") };
        Ok(Out::Eval(v.iter().filter_map(|x| x.args_of("Rule")).find(|r| r[0] == a[1]).map_or(a[2].clone(), |r| r[1].clone())))
    }).cite("Wolfram Language documentation, PaneSelector; followed by hand").examples(&[("PaneSelector[{1 -> \"one\", 2 -> \"two\"}, 2]", "\"two\""), ("PaneSelector[{1 -> \"one\"}, 5, \"many\"]", "\"many\""), ("PaneSelector[{1, 2}, 1]", "refused Write it as")]),
    // ---------- in words ----------
    Entry::kind("ChoiceList", "two or more things to choose from: red, green, blue", is_choices).read(read_choices).samples(&[("red, green, blue", "{\"red\", \"green\", \"blue\"}"), ("1, 2 or 5", "{1, 2, 5}")]),
    Entry::kind("WebAddress", "an address: https://example.com", |e| e.as_str().is_some_and(address)).read(read_address).samples(&[("https://example.com/a", "\"https://example.com/a\""), ("www.example.com", "\"https://www.example.com\"")]),
    Entry::run("SlidFormula[f: Formula, letter: Variable, from: RealValue, to: RealValue] -> Any", "a formula with a slider for one of its letters: its value, or its graph if another letter is left", Exact, slid).cite(TOLD)
        .ask(&["{f} with [a] slider for {letter} from {from} to {to}", "[a] slider for {letter} in {f} from {from} to {to}", "(plot|graph|draw|show) {f} with [a] slider for {letter} from {from} to {to}", "(plot|graph|draw|show) {f} with [a] {letter} slider from {from} to {to}", "{f} where {letter} is a slider from {from} to {to}", "(interactive|dynamic|movable) (plot|graph) of {f} for {letter} from {from} to {to}", "(interactive|dynamic|movable) (plot|graph) of {f} with {letter} from {from} to {to}", "see how {f} changes (when|as) {letter} goes from {from} to {to}", "how does {f} change (when|as|if) {letter} (goes|moves|runs|varies|changes) from {from} to {to}", "vary {letter} from {from} to {to} in {f}", "manipulate {f} for {letter} from {from} to {to}", "manipulate {f} with {letter} from {from} to {to}", "{f} with {letter} from {from} to {to} slider"])
        .examples(&[("a sin(x) with a slider for a from 1 to 5", "Manipulate[Plot[a Sin[x], {x, -10, 10}], {a, 1, 5}]"), ("a^2 + 1 with a slider for a from 0 to 10", "Manipulate[1 + a^2, {a, 0, 10}]"), ("vary b from 0 to 3 in x^2 + b x", "Manipulate[Plot[b x + x^2, {x, -10, 10}], {b, 0, 3}]"),
            ("SlidFormula[a^2, b, 0, 1]", "refused There is no b"), ("SlidFormula[a^2, a, 1, 0]", "refused smaller number"), ("SlidFormula[a b c, a, 0, 1]", "refused other letters")]),
    Entry::run("RunningFormula[f: Formula, letter: Variable, from: RealValue, to: RealValue] -> Any", "the graph of a formula while one of its letters runs through a range", Exact, |cx, a| match slid(cx, a)? { Out::Done(e) => Ok(Out::Done(Expr::call("Animate", e.args().to_vec()))), o => Ok(o) }).cite(TOLD)
        .ask(&["(animate|animation of) {f} for {letter} from {from} to {to}", "(animate|animation of) {f} (as|when|while|with|where) {letter} (goes|runs|moves|going|running|) from {from} to {to}", "(animate|animation of) {f} from {letter} = {from} to {to}", "(make|show|draw|create) [me] [an] animation of {f} for {letter} from {from} to {to}"])
        .examples(&[("animate sin(x + t) for t from 0 to 6", "Animate[Plot[Sin[t + x], {x, -10, 10}], {t, 0, 6}]")]),
    Entry::kind("SliderStep", "a number above 0, or Automatic", |e| e.is_sym("Automatic") || positive(e)).read(|t| Rat::parse(t.trim()).map(Expr::rat).filter(positive)).samples(&[("0.1", "1/10"), ("2", "2")]),
    Entry::run("SliderOf[from: RealValue, to: RealValue, step: SliderStep = Automatic] -> DynamicModule", "a slider with its value beside it", Exact, slider).cite(TOLD)
        .ask(&["[a] slider from {from} to {to}", "slider {from} to {to}", "(make|create|show|give|draw) [me] [a] slider (going|that goes|that runs) from {from} to {to}", "[a] slider (between|for numbers from|with a range from|that goes from|going from) {from} (and|to) {to}", "(make|create|show|give|draw) [me] [a] slider from {from} to {to}", "[a] slider from {from} to {to} (in steps of|with step|with a step of|step|by) {step}", "(make|create|show|give|draw) [me] [a] slider from {from} to {to} (in steps of|with step|with a step of|step|by) {step}"])
        .examples(&[("slider from 0 to 10", "DynamicModule[{a = 0}, Column[{Slider[Dynamic[a], {0, 10}], Dynamic[a]}]]"), ("a slider from 0 to 1 in steps of 0.1", "SliderOf[0, 1, 1/10]"), ("slider from 0 to 2 pi", "DynamicModule[{a = 0}, Column[{Slider[Dynamic[a], {0, 2 Pi}], Dynamic[a]}]]"), ("slider from 0 to 1000 step 50", "DynamicModule[{a = 0}, Column[{Slider[Dynamic[a], {0, 1000, 50}], Dynamic[a]}]]"), ("SliderOf[5, 1]", "refused smaller number"), ("SliderOf[0, 1, 2]", "refused longer than the way")]),
    Entry::run("MenuOf[choices: ChoiceList] -> DynamicModule", "a menu of some things, and what was chosen", Exact, menu).cite(TOLD)
        .ask(&["[a] (dropdown list|drop down list|drop-down list|select list) (of|with|for|from) {choices}", "(dropdown menu|drop down menu|drop-down menu|dropdown|drop down|drop-down|popup menu|select menu|select box) (of|with|for|from) {choices}", "(make|create|show|give) [me] [a] (dropdown menu|drop down menu|drop-down menu|dropdown|drop down|popup menu|select menu) (of|with|for|from) {choices}", "[a] menu (to choose|to pick|to select|for choosing) (from|between|) {choices}"])
        .examples(&[("dropdown menu of red, green, blue", "DynamicModule[{a = \"red\"}, Column[{PopupMenu[Dynamic[a], {\"red\", \"green\", \"blue\"}], Dynamic[a]}]]")]),
    Entry::run("ChoicesOf[choices: ChoiceList] -> DynamicModule", "a row of choices of which one is taken, and which one", Exact, buttons).cite(TOLD)
        .ask(&["(radio buttons|radio button|radiobuttons|choice buttons) (of|with|for|from) {choices}", "(make|create|show|give) [me] (radio buttons|choice buttons) (of|with|for|from) {choices}", "buttons to (choose|pick|select) (from|between|) {choices}"])
        .examples(&[("radio buttons for small, medium, large", "DynamicModule[{a = \"small\"}, Column[{RadioButtonBar[Dynamic[a], {\"small\", \"medium\", \"large\"}], Dynamic[a]}]]")]),
    Entry::run("ProgressOf[part: Number, whole: Number = 1] -> ProgressIndicator", "a bar that shows how much of something is done", Exact, progress).cite("a quotient")
        .ask(&["(progress bar|progress indicator|progressbar|loading bar) (of|for|at|with|showing|) {part} (of|out of|from) {whole}", "(progress bar|progress indicator|progressbar|loading bar) (of|for|at|with|showing|) {part}", "(make|create|show|draw|give) [me] [a] (progress bar|progress indicator|progressbar) (of|for|at|with|showing|) {part}", "(make|create|show|draw|give) [me] [a] (progress bar|progress indicator|progressbar) (of|for|at|with|showing|) {part} (of|out of|from) {whole}"])
        .examples(&[("progress bar 30 %", "ProgressIndicator[3/10]"), ("progress bar for 3 of 12", "ProgressIndicator[1/4]"), ("ProgressOf[5, 4]", "refused between nothing and all"), ("ProgressOf[1, 0]", "refused more than 0")]),
    Entry::means("LinkTo[address: WebAddress] -> Hyperlink", "a link to an address", "Hyperlink[address]").ask(&["(make|create|give|show) [me] [a] (link|hyperlink|clickable link) to {address}", "(link|hyperlink|clickable link) to {address}"])
        .examples(&[("link to https://example.com", "Hyperlink[\"https://example.com\"]")]),
    // ---------- small calculators ----------
    Entry::means("TipCalculator -> DynamicModule", "a form for a bill, a tip and the people who share it", "DynamicModule[{bill = 50, tip = 15, people = 2}, Grid[{{\"Bill\", InputField[Dynamic[bill], Number]}, {\"Tip in %\", Slider[Dynamic[tip], {0, 30, 1}]}, {\"People\", Slider[Dynamic[people], {1, 20, 1}]}, {\"Tip\", Dynamic[NumberForm[N[bill tip/100, 20], {12, 2}]]}, {\"Total\", Dynamic[NumberForm[N[bill (1 + tip/100), 20], {12, 2}]]}, {\"Each pays\", Dynamic[NumberForm[N[bill (1 + tip/100)/people, 20], {12, 2}]]}}]]")
        .ask(&[concat!("[a] (tip|gratuity|tip and split|bill splitting|bill split|split the bill|restaurant tip) ", sort!())]).cite(SUMS)
        .examples(&[("tip calculator", "DynamicModule[{bill = 50, tip = 15, people = 2}, Grid[{{\"Bill\", InputField[Dynamic[bill], Number]}, {\"Tip in %\", Slider[Dynamic[tip], {0, 30, 1}]}, {\"People\", Slider[Dynamic[people], {1, 20, 1}]}, {\"Tip\", Dynamic[NumberForm[N[bill tip/100, 20], {12, 2}]]}, {\"Total\", Dynamic[NumberForm[N[bill (1 + tip/100), 20], {12, 2}]]}, {\"Each pays\", Dynamic[NumberForm[N[bill (1 + tip/100)/people, 20], {12, 2}]]}}]]"), ("Part[ControlReplay[TipCalculator, {bill -> 80, tip -> 20, people -> 4}], -1, 1, 6, 2]", "NumberForm[N[24, 20], {12, 2}]"), ("Part[ControlReplay[TipCalculator, {bill -> 80, tip -> 20, people -> 4}], -1, 1, 4, 2]", "NumberForm[N[16, 20], {12, 2}]")]),
    Entry::run("TipForm[people: Integer] -> DynamicModule", "the form for a tip, set to a number of people", Exact, |cx, a| {
        if !(1..=20).contains(&a[0].as_i64().unwrap_or(0)) { return cx.refuse(No::Input, "The form is for 1 to 20 people") }
        let form = cx.value(&Expr::sym("TipCalculator"))?;
        Ok(Out::Done(form.subst_raw(&Expr::call("Set", vec![Expr::sym("people"), Expr::from(2)]), &Expr::call("Set", vec![Expr::sym("people"), a[0].clone()]))))
    }).cite(SUMS)
        .ask(&["[a] (tip|bill|bill splitting|split the bill) calculator (for|with) {people} (people|persons|friends|of us)"])
        .examples(&[("tip calculator for 4 people", "TipForm[4]"), ("Part[ControlReplay[TipForm[5], {bill -> 100}], -1, 1, 6, 2]", "NumberForm[N[23, 20], {12, 2}]"), ("TipForm[0]", "refused 1 to 20")]),
    Entry::means("PercentCalculator -> DynamicModule", "a form for the three usual questions about percent", "DynamicModule[{p = 15, x = 80, a = 20, b = 25}, Grid[{{\"Percent\", InputField[Dynamic[p], Number]}, {\"of\", InputField[Dynamic[x], Number]}, {\"is\", Dynamic[p x/100]}, {\"First number\", InputField[Dynamic[a], Number]}, {\"Second number\", InputField[Dynamic[b], Number]}, {\"Change in %\", Dynamic[If[a > 0, 100 (b - a)/a, \"none: the first number must be above 0\"]]}, {\"First in % of second\", Dynamic[If[b > 0, 100 a/b, \"none: the second number must be above 0\"]]}}]]")
        .ask(&[concat!("[a] (percent|percentage|percentages|percent change|percentage change|percentage increase|percent increase|percentage decrease|percentage difference) ", sort!())]).cite(SUMS)
        .examples(&[("percentage calculator", "DynamicModule[{p = 15, x = 80, a = 20, b = 25}, Grid[{{\"Percent\", InputField[Dynamic[p], Number]}, {\"of\", InputField[Dynamic[x], Number]}, {\"is\", Dynamic[p x/100]}, {\"First number\", InputField[Dynamic[a], Number]}, {\"Second number\", InputField[Dynamic[b], Number]}, {\"Change in %\", Dynamic[If[a > 0, 100 (b - a)/a, \"none: the first number must be above 0\"]]}, {\"First in % of second\", Dynamic[If[b > 0, 100 a/b, \"none: the second number must be above 0\"]]}}]]"), ("Part[ControlReplay[PercentCalculator, {p -> 20, x -> 60}], -1, 1, 3, 2]", "12"), ("Part[ControlReplay[PercentCalculator, {a -> 40, b -> 50}], -1, 1, 6, 2]", "25"), ("Part[ControlReplay[PercentCalculator, {a -> 40, b -> 50}], -1, 1, 7, 2]", "80"), ("Part[ControlReplay[PercentCalculator, {a -> 0}], -1, 1, 6, 2]", "\"none: the first number must be above 0\"")]),
    Entry::means("TemperatureConverter -> DynamicModule", "a slider for a temperature in Celsius, with Fahrenheit and Kelvin", "DynamicModule[{c = 20}, Grid[{{\"Celsius\", Slider[Dynamic[c], {-50, 150, 1}]}, {\"or type it\", InputField[Dynamic[c], Number]}, {\"Fahrenheit\", Dynamic[9 c/5 + 32]}, {\"Kelvin\", Dynamic[c + 27315/100]}}]]")
        .ask(&["[a] (temperature|celsius to fahrenheit|celsius fahrenheit|fahrenheit to celsius|temperature conversion) (converter|calculator|tool|slider)"]).cite(SUMS)
        .examples(&[("temperature converter", "DynamicModule[{c = 20}, Grid[{{\"Celsius\", Slider[Dynamic[c], {-50, 150, 1}]}, {\"or type it\", InputField[Dynamic[c], Number]}, {\"Fahrenheit\", Dynamic[9 c/5 + 32]}, {\"Kelvin\", Dynamic[c + 27315/100]}}]]"), ("Part[ControlReplay[TemperatureConverter, {c -> 100}], -1, 1, 3, 2]", "212"), ("Part[ControlReplay[TemperatureConverter, {c -> -40}], -1, 1, 3, 2]", "-40")]),
    Entry::means("LengthConverter -> DynamicModule", "a form that changes a length from one unit to another", "DynamicModule[{x = 1, from = \"mi\", to = \"km\"}, Grid[{{\"Length\", InputField[Dynamic[x], Number]}, {\"in\", PopupMenu[Dynamic[from], {\"mm\", \"cm\", \"m\", \"km\", \"in\", \"ft\", \"yd\", \"mi\"}]}, {\"to\", PopupMenu[Dynamic[to], {\"mm\", \"cm\", \"m\", \"km\", \"in\", \"ft\", \"yd\", \"mi\"}]}, {\"is\", Dynamic[UnitConvert[Quantity[x, from], to]]}}]]")
        .ask(&["[a] (length|length unit|metric to imperial length|length conversion) (converter|calculator|tool)"]).cite(SUMS)
        .examples(&[("length converter", "DynamicModule[{x = 1, from = \"mi\", to = \"km\"}, Grid[{{\"Length\", InputField[Dynamic[x], Number]}, {\"in\", PopupMenu[Dynamic[from], {\"mm\", \"cm\", \"m\", \"km\", \"in\", \"ft\", \"yd\", \"mi\"}]}, {\"to\", PopupMenu[Dynamic[to], {\"mm\", \"cm\", \"m\", \"km\", \"in\", \"ft\", \"yd\", \"mi\"}]}, {\"is\", Dynamic[UnitConvert[Quantity[x, from], to]]}}]]"), ("Part[ControlReplay[LengthConverter, {x -> 2, from -> \"ft\", to -> \"in\"}], -1, 1, 4, 2]", "Quantity[24, \"in\"]"), ("Part[ControlReplay[LengthConverter, {x -> 1}], -1, 1, 4, 2]", "Quantity[1609344/1000000, \"km\"]")]),
    Entry::kind("LengthUnit", "mm, cm, m, km, in, ft, yd or mi", |e| e.as_str().is_some_and(|t| LENGTHS.iter().any(|(s, _)| *s == t))).read(|t| {
        let t = t.trim().to_lowercase();
        LENGTHS.iter().find(|(s, n)| *s == t || n.split('|').any(|n| n == t)).map(|(s, _)| Expr::str(*s))
    }).samples(&[("cm", "\"cm\""), ("inches", "\"in\"")]),
    Entry::run("LengthForm[from: LengthUnit, to: LengthUnit] -> DynamicModule", "the form for lengths, set to two units", Exact, |_, a| {
        let set = |n: &str, v: &Expr| Expr::call("Set", vec![Expr::sym(n), v.clone()]);
        let unit = |n: &str| Expr::call("PopupMenu", vec![Expr::call("Dynamic", vec![Expr::sym(n)]), Expr::list(LENGTHS.iter().map(|(s, _)| Expr::str(*s)).collect())]);
        let row = |t: &str, e: Expr| Expr::list(vec![Expr::str(t), e]);
        let is = Expr::call("UnitConvert", vec![Expr::call("Quantity", vec![Expr::sym("x"), Expr::sym("from")]), Expr::sym("to")]);
        Ok(Out::Done(Expr::call("DynamicModule", vec![Expr::list(vec![set("x", &Expr::from(1)), set("from", &a[0]), set("to", &a[1])]), Expr::call("Grid", vec![Expr::list(vec![
            row("Length", Expr::call("InputField", vec![Expr::call("Dynamic", vec![Expr::sym("x")]), Expr::sym("Number")])), row("in", unit("from")), row("to", unit("to")), row("is", Expr::call("Dynamic", vec![is]))])])])))
    }).cite(SUMS)
        .ask(&["[a] {from} to {to} (converter|calculator|conversion calculator)", "[a] {from} (into|in) {to} converter"])
        .examples(&[("cm to inches converter", "LengthForm[\"cm\", \"in\"]"), ("LengthForm[\"mi\", \"km\"]", "LengthConverter"), ("Part[ControlReplay[LengthForm[\"ft\", \"in\"], {x -> 2}], -1, 1, 4, 2]", "Quantity[24, \"in\"]")]),
    Entry::means("RuleOfThreeCalculator -> DynamicModule", "a form for the rule of three: if so much belongs to so much, how much belongs to that", "DynamicModule[{a = 3, b = 9/2, c = 7}, Grid[{{\"If\", InputField[Dynamic[a], Number]}, {\"belongs to\", InputField[Dynamic[b], Number]}, {\"then\", InputField[Dynamic[c], Number]}, {\"belongs to\", Dynamic[If[a == 0, \"nothing: the first number is 0\", b c/a]]}}]]")
        .ask(&[concat!("[a] (rule of three|rule of 3|proportion|proportions|cross multiplication) ", sort!())]).cite(SUMS)
        .examples(&[("rule of three calculator", "DynamicModule[{a = 3, b = 9/2, c = 7}, Grid[{{\"If\", InputField[Dynamic[a], Number]}, {\"belongs to\", InputField[Dynamic[b], Number]}, {\"then\", InputField[Dynamic[c], Number]}, {\"belongs to\", Dynamic[If[a == 0, \"nothing: the first number is 0\", b c/a]]}}]]"), ("Part[ControlReplay[RuleOfThreeCalculator, {a -> 2, b -> 5, c -> 6}], -1, 1, 4, 2]", "15"), ("Part[ControlReplay[RuleOfThreeCalculator, {a -> 0}], -1, 1, 4, 2]", "\"nothing: the first number is 0\"")]),
    Entry::means("RightTriangleCalculator -> DynamicModule", "two sliders for the short sides of a right triangle, with the long side, the area and the perimeter", "DynamicModule[{a = 3, b = 4}, Grid[{{\"a\", Slider[Dynamic[a], {1, 20, 1/2}]}, {\"b\", Slider[Dynamic[b], {1, 20, 1/2}]}, {\"long side c\", Dynamic[Sqrt[a^2 + b^2]]}, {\"area\", Dynamic[a b/2]}, {\"perimeter\", Dynamic[a + b + Sqrt[a^2 + b^2]]}}]]")
        .ask(&[concat!("[a] (pythagoras|pythagorean theorem|pythagorean|right triangle|hypotenuse) ", sort!())]).cite(SUMS)
        .examples(&[("pythagoras calculator", "DynamicModule[{a = 3, b = 4}, Grid[{{\"a\", Slider[Dynamic[a], {1, 20, 1/2}]}, {\"b\", Slider[Dynamic[b], {1, 20, 1/2}]}, {\"long side c\", Dynamic[Sqrt[a^2 + b^2]]}, {\"area\", Dynamic[a b/2]}, {\"perimeter\", Dynamic[a + b + Sqrt[a^2 + b^2]]}}]]"), ("Part[ControlReplay[RightTriangleCalculator, {a -> 5, b -> 12}], -1, 1, 3, 2]", "13"), ("Part[ControlReplay[RightTriangleCalculator, {a -> 5, b -> 12}], -1, 1, 5, 2]", "30")]),
    Entry::means("CircleCalculator -> DynamicModule", "a slider for the radius of a circle, with its circumference and its area", "DynamicModule[{r = 5}, Grid[{{\"radius\", Slider[Dynamic[r], {0, 20, 1/2}]}, {\"or type it\", InputField[Dynamic[r], Number]}, {\"diameter\", Dynamic[2 r]}, {\"circumference\", Dynamic[N[2 Pi r, 6]]}, {\"area\", Dynamic[N[Pi r^2, 6]]}}]]")
        .ask(&[concat!("[a] (circle|circle area|area of a circle|circumference) ", sort!())]).cite(SUMS)
        .examples(&[("circle calculator", "DynamicModule[{r = 5}, Grid[{{\"radius\", Slider[Dynamic[r], {0, 20, 1/2}]}, {\"or type it\", InputField[Dynamic[r], Number]}, {\"diameter\", Dynamic[2 r]}, {\"circumference\", Dynamic[N[2 Pi r, 6]]}, {\"area\", Dynamic[N[Pi r^2, 6]]}}]]"), ("Part[ControlReplay[CircleCalculator, {r -> 2}], -1, 1, 3, 2]", "4"), ("Part[ControlReplay[CircleCalculator, {r -> 2}], -1, 1, 5, 2]", "N[4 Pi, 6]")]),
    Entry::means("SpeedCalculator -> DynamicModule", "a form for a distance and a time, with the speed and the time for each kilometre", "DynamicModule[{km = 10, min = 50}, Grid[{{\"Distance in km\", InputField[Dynamic[km], Number]}, {\"Time in minutes\", InputField[Dynamic[min], Number]}, {\"Speed in km/h\", Dynamic[If[min > 0, 60 km/min, \"none: the time must be above 0\"]]}, {\"Minutes for each km\", Dynamic[If[km > 0, min/km, \"none: the distance must be above 0\"]]}}]]")
        .ask(&[concat!("[a] (speed|speed distance time|distance speed time|distance time speed|average speed|pace|running pace) ", sort!())]).cite(SUMS)
        .examples(&[("speed calculator", "DynamicModule[{km = 10, min = 50}, Grid[{{\"Distance in km\", InputField[Dynamic[km], Number]}, {\"Time in minutes\", InputField[Dynamic[min], Number]}, {\"Speed in km/h\", Dynamic[If[min > 0, 60 km/min, \"none: the time must be above 0\"]]}, {\"Minutes for each km\", Dynamic[If[km > 0, min/km, \"none: the distance must be above 0\"]]}}]]"), ("Part[ControlReplay[SpeedCalculator, {km -> 120, min -> 90}], -1, 1, 3, 2]", "80"), ("Part[ControlReplay[SpeedCalculator, {km -> 5, min -> 30}], -1, 1, 4, 2]", "6")]),
    Entry::means("ClickCounter -> DynamicModule", "a number with buttons that count up, down and back to 0", "DynamicModule[{n = 0}, Column[{Dynamic[Style[n, 32]], Row[{Button[\"+ 1\", n = n + 1], Button[\"- 1\", n = n - 1], Button[\"Back to 0\", n = 0]}, \" \"]}]]")
        .ask(&["(click|tally|people|head) (counter|counting app)", "(make|create|show|give) [me] [a] (click|tally|simple|people|) counter", "[a] counter with [a] (button|buttons|plus and minus buttons|plus button)", "[a] button that counts [(clicks|up)]"]).cite(SUMS)
        .examples(&[("click counter", "DynamicModule[{n = 0}, Column[{Dynamic[Style[n, 32]], Row[{Button[\"+ 1\", n = n + 1], Button[\"- 1\", n = n - 1], Button[\"Back to 0\", n = 0]}, \" \"]}]]"), ("Part[ControlReplay[ClickCounter, {\"+ 1\", \"+ 1\", \"+ 1\", \"- 1\"}], -1, 1, 1]", "Style[2, 32]")]),
    // ---------- not yet ----------
    Entry::planned("Locator[p: Any] -> Layout", "a point in a picture that is pulled and moves a letter; two sliders do the same today"),
    Entry::planned("LocatorPane[p: Any, picture: Any] -> Layout", "a picture with points that can be pulled"),
    Entry::planned("ClickPane[picture: Any, does: Any] -> Layout", "a picture that says where it was clicked"),
    Entry::planned("Slider2D[p: Any] -> Layout", "a field in which one point moves two numbers; two sliders do the same today"),
    Entry::planned("IntervalSlider[r: Any] -> Layout", "a slider with two ends"),
    Entry::planned("ColorSlider[c: Any] -> Layout", "a field to choose a colour from"),
    Entry::planned("CheckboxBar[a: Any, choices: List] -> Layout", "several boxes to tick, for a list of values; a Checkbox for each does the same today"),
    Entry::planned("TogglerBar[a: Any, choices: List] -> Layout", "several buttons that can be pressed at once"),
    Entry::planned("ActionMenu[title: Any, actions: Any] -> Layout", "a menu of things to do; several buttons do the same today"),
    Entry::planned("MenuView[views: List] -> Layout", "several things of which a menu shows one; TabView does nearly the same today"),
    Entry::planned("SlideView[views: List] -> Layout", "several things, shown one after the other"),
    Entry::planned("FlipView[views: List] -> Layout", "two things that change places when they are clicked"),
    Entry::planned("ListAnimate[pictures: List] -> Layout", "pictures one after the other as a film"),
    Entry::planned("Trigger[a: Any] -> Layout", "a button that lets a letter run once"),
    Entry::planned("Clock[range: Any = 1] -> Number", "a number that runs with the time").ask(&["(stopwatch|stop watch|start a stopwatch|online stopwatch)", "(set|start|make) [me] [a] timer", "(countdown timer|countdown clock|egg timer|kitchen timer|pomodoro timer)"]),
    Entry::planned("UnitConverter[] -> DynamicModule", "one form for all kinds of units; today \"length converter\" and \"temperature converter\" are forms, and a line such as \"5 miles in km\" converts anything").ask(&["[a] (unit|units|measurement|metric|unit conversion) (converter|conversion calculator|conversion tool)"]),
    Entry::planned("Countdown[time: Time] -> Number", "the time that is left, second by second").ask(&["(set|start|make) [me] [a] timer (for|of) {time}", "(countdown|countdown timer|egg timer|kitchen timer|timer) [(for|of)] {time}"]),
    Entry::planned("Refresh[x: Any, UpdateInterval -> Any = 1] -> Any", "a result that is worked out again after some seconds"),
    Entry::planned("CurrentValue[what: Any] -> Any", "what the mouse and the keys are doing at this moment"),
    Entry::planned("EventHandler[x: Any, does: Any] -> Layout", "something that answers to clicks and keys"),
    Entry::planned("Bookmarks -> Any", "places of the sliders that are kept under a name; a notebook keeps the last one today"),
    Entry::planned("Deployed[x: Any] -> Layout", "a form whose texts cannot be changed; here they never can"),
]);
