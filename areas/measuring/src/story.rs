//! Whole sentences about measurements: "my result is 9.6 but it should be 9.81, what is the percentage error". The values are
//! taken out, and every word that is left has to be one of those below. An unknown word may change what is meant, so with one
//! the sentence is refused here.
use crate::read::*;
use quod_area::fold;
use quod_expr::Expr;

/// Things that people measure or measure with, and words that carry nothing.
pub const FILL: &[&str] = &[
    "a", "an", "the", "i", "we", "you", "my", "our", "your", "it", "its", "it's", "this", "that", "of", "for", "in", "on", "at", "to", "is", "are", "was", "were", "be", "do", "does", "did", "have", "has", "had", "got", "get", "gets", "gave", "gives", "give", "and", "then", "again", "or", "but", "with", "as", "if", "when", "while", "from", "by", "so", "can", "could", "should", "would", "will", "must", "need", "there", "here", "me", "us", "they", "them", "these", "those", "one", "each", "other",
    "what", "what's", "whats", "how", "which", "find", "calculate", "tell", "please", "show", "big", "large", "much", "many", "often", "well", "good", "far", "result", "results", "value", "values", "measured", "measure", "measuring", "measurement", "measurements", "measures", "reading", "readings", "reads", "read", "shows", "showed", "says", "said", "found", "obtained", "same", "thing", "object", "something",
    "desk", "table", "kitchen", "certificate", "sprinter", "runner", "hand", "by", "board", "rod", "stick", "wire", "string", "pencil", "book", "box", "stone", "ball", "coin", "block", "bar", "piece", "sample", "samples", "scale", "scales", "balance", "ruler", "tape", "thermometer", "voltmeter", "multimeter", "ammeter", "meter", "instrument", "device", "sensor", "stopwatch", "watch", "clock", "pendulum", "lab", "labs", "laboratory", "laboratories", "group", "groups", "student", "students", "team", "teams", "person", "people", "experiment", "experiments", "experimental", "two", "three", "four", "five",
    "length", "mass", "weight", "time", "voltage", "current", "temperature", "distance", "height", "density", "speed", "gravity", "g", "volume", "radius",
];
const TRUE: &[&str] = &["true", "actual", "real", "really", "actually", "accepted", "exact", "correct", "expected", "theoretical", "literature", "should", "supposed", "book", "textbook"];
const MISS: &[&str] = &["error", "percent", "percentage", "relative", "absolute", "off", "wrong", "deviation"];
const AGREE: &[&str] = &["agree", "agrees", "agreement", "consistent", "compatible", "same", "different", "differ", "match", "equal", "contradict", "conflict", "significantly", "within", "error", "errors", "uncertainty", "uncertainties"];
const MEAN: &[&str] = &["average", "averages", "mean", "weighted", "weights", "weight", "their", "combine", "combined", "combining", "merge", "best", "estimate", "error", "errors", "uncertainty", "uncertainties", "them", "these", "into", "independent"];
const AGAIN: &[&str] = &["error", "uncertainty", "mean", "average", "standard", "best", "estimate", "long", "heavy", "times", "twice", "repeated", "repeatedly", "weighed", "timed", "trials", "seconds", "thick", "wide", "high", "tall"];
const STACK: &[&str] = &["together", "stack", "stacked", "glued", "row", "pile", "piled", "end", "total", "long", "thick", "tall", "high", "tolerance", "overall", "thickness", "joined", "boards", "plates", "parts", "pieces", "blocks", "discs", "washers", "spacers", "bricks", "tiles", "rods", "sheets", "layers", "books", "boxes", "sticks", "planks", "bars"];
const DEVICE: &[&str] = &["accuracy", "absolute", "accurate", "error", "wrong", "uncertainty", "off", "limit"];
const DIGITS: &[&str] = &["digits", "digit", "figures", "significant", "decimals", "decimal", "places", "round", "rounded", "report", "write", "correctly", "properly", "sensible"];
const STEP: &[&str] = &["resolution", "division", "divisions", "graduation", "graduations", "marks", "steps", "step", "smallest", "uncertainty", "error", "standard"];
const ONCE: &[&str] = &["single", "one", "reading", "measurement", "value", "standard", "uncertainty", "error", "deviation", "sd", "scatter"];
const WIDER: &[&str] = &["expanded", "uncertainty", "standard", "k", "=", "coverage", "factor", "certificate", "calibration"];
const SHARE: &[&str] = &["accurate", "within", "uncertainty", "error", "percentage", "percent", "relative", "fractional", "accuracy"];
const SMALL: &[&str] = &["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];

struct Told { values: Vec<Expr>, gaps: Vec<Vec<String>> }
/// The values in the order in which they stand, and the words before, between and behind them.
fn told(t: &str) -> Option<Told> {
    let w: Vec<&str> = t.split_whitespace().collect();
    let (mut values, mut gaps, mut k) = (vec![], vec![vec![]], 0);
    while k < w.len() {
        if !w[k].trim_start_matches(['(', '-', '.']).starts_with(|c: char| c.is_ascii_digit()) {
            for p in w[k].split([',', ';', '?', '!', '(', ')', ':', '.']) { if !p.is_empty() { gaps.last_mut()?.push(fold(p)) } }
            k += 1;
            continue;
        }
        // As far as it is one value: 12.1 ± 0.3 V. A word at its end is a unit only if it cannot be a small word
        let (n, v) = (1..=5.min(w.len() - k)).rev().filter(|n| !["in", "a", "at", "as", "h", "is"].contains(&w[k + n - 1])).filter(|n| *n == 1 || !w[k..k + n - 1].iter().any(|p| p.ends_with([',', ';', ':']))).find_map(|n| value(w[k..k + n].join(" ").trim_end_matches([',', ';', '?', ':', '.'])).map(|v| (n, v)))?;
        values.push(v);
        gaps.push(vec![]);
        k += n;
    }
    Some(Told { values, gaps })
}
/// For the index: a text without one of these is none of this kind.
pub fn told_by(f: &mut dyn FnMut(&str)) {
    [MISS, AGREE, MEAN, AGAIN, STACK, DEVICE, DIGITS].into_iter().flatten().for_each(|w| f(w))
}
/// The sentence as a call.
pub fn story(t: &str) -> Option<Expr> {
    if t.len() > 400 || !t.contains(|c: char| c.is_ascii_digit()) || !t.contains(' ') { return None }
    let t = signs(t).replace('%', " % ").replace("± ", "±").replace(" ±", "±").replace('±', " ± ");
    // 1 % is one value; a sign without a number before it is a word
    let t = t.split_whitespace().fold(String::new(), |mut t, w| { if w == "%" { if t.ends_with(|c: char| c.is_ascii_digit()) { t.push('%') } else { t += " percent" } } else { t.push(' '); t += w } t });
    let Told { mut values, gaps } = told(&t)?;
    let words: Vec<&str> = gaps.iter().flatten().map(|w| &w[..]).collect();
    let any = |w: &[&str]| words.iter().any(|x| w.contains(x));
    let only = |w: &[&[&str]]| words.iter().all(|x| FILL.contains(x) || w.iter().any(|w| w.contains(x)));
    let near = |k: usize| gaps[k].iter().any(|w| TRUE.contains(&&w[..]));
    let off = values.iter().filter(|v| is_uncertain(v)).count();
    let share = |v: &Expr| unit_of(v) == "%";
    let make = |n: &str, a: Vec<Expr>| Some(Expr::call(n, a));
    // Between equal readings stands nothing but a comma or "and"
    let row = |n: usize| gaps[1..n].iter().all(|g| g.iter().all(|w| ["and", "then", "again", "or"].contains(&&w[..])));
    match &values[..] {
        [_] if off == 0 && any(&["single", "one"]) && any(&["reading", "measurement", "value"]) && any(&["uncertainty", "error", "deviation", "sd", "scatter"]) && only(&[ONCE]) => make("MeasuringTerm", vec![s("one reading")]),
        // 9.6 where 9.81 is right
        [a, b] if off < 2 && !share(a) && !share(b) && any(MISS) && only(&[MISS, TRUE]) => {
            // "9.81 is the true value": the word stands behind its value
            let behind = |k: usize| gaps[k + 1].first().is_some_and(|w| w == "is") && near(k + 1);
            let from = gaps[1] == ["from"] && any(&["off", "wrong"]);
            match (near(0), near(1)) {
                _ if from => make("MeasurementError", vec![a.clone(), b.clone()]),
                (false, true) if !behind(0) => make("MeasurementError", vec![a.clone(), b.clone()]),
                (true, false) => make("MeasurementError", vec![b.clone(), a.clone()]),
                (false, false) if behind(1) => make("MeasurementError", vec![a.clone(), b.clone()]),
                _ => None,
            }
        }
        [a, b] if off > 0 && any(&["agree", "agrees", "agreement", "consistent", "compatible", "same", "different", "differ", "match", "equal", "contradict", "conflict"]) && only(&[AGREE, TRUE]) => make("MeasurementsAgree", vec![a.clone(), b.clone()]),
        [v, ..] if off == values.len() && off > 1 && any(&["average", "averages", "mean", "weighted", "combine", "combined", "combining", "merge", "best"]) && only(&[MEAN]) && row(off) && !share(v) => make("CombineMeasurements", vec![Expr::list(values)]),
        [_, ..] if off == 0 && values.len() > 2 && any(&["measured", "measure", "measurements", "measuring", "readings", "weighed", "timed", "times", "repeated", "trials"]) && any(&["error", "uncertainty", "mean", "average", "how", "best", "result"]) && only(&[AGAIN]) && row(values.len()) => {
            let u = unit_of(values.last()?).to_string();
            if values.iter().any(|v| !["", &u[..]].contains(&unit_of(v))) { return None }
            for v in &mut values { *v = quod_area::unit::quantity(inner(v).clone(), &u) }
            Some(Expr::call("RepeatedMeasurement", vec![Expr::list(values)]))
        }
        // three boards of 20 ± 0.5 mm glued together
        [.., v] if off == 1 && is_uncertain(v) && values.len() < 3 && any(&["together", "stack", "stacked", "glued", "row", "pile", "piled", "end", "total", "tolerance", "overall", "joined"]) && only(&[STACK, SMALL]) => {
            let n = match &values[..] { [n, _] if gaps[0].iter().all(|w| !SMALL.contains(&&w[..])) => n.as_i64()?, [_] => { let mut n = gaps[0].iter().filter_map(|w| SMALL.iter().position(|x| x == w)); let first = n.next()?; if n.next().is_some() { return None } first as i64 + 2 } _ => return None };
            (2..=200).contains(&n).then(|| Expr::call("ToleranceStack", vec![Expr::list(vec![v.clone(); n as usize])]))
        }
        [a, b] if off == 0 && share(a) != share(b) && any(&["accuracy", "accurate"]) && only(&[DEVICE]) => { let (p, v) = if share(a) { (a, b) } else { (b, a) }; make("InstrumentAccuracy", vec![v.clone(), p.clone()]) }
        // 100.0021 g with expanded uncertainty 0.0008 g at k = 2
        [.., u, k] if off == 0 && values.len() < 4 && unit_of(k).is_empty() && !unit_of(u).is_empty() && any(&["expanded"]) && any(&["standard"]) && only(&[WIDER]) && gaps[values.len() - 1].iter().any(|w| w == "k" || w == "factor") => make("StandardFromExpanded", vec![u.clone(), k.clone()]),
        [u] if off == 0 && any(&["resolution", "division", "divisions", "graduation", "graduations"]) && any(&["uncertainty", "error"]) && only(&[STEP]) => make("ResolutionUncertainty", vec![u.clone()]),
        // 250 g, accurate to 2 g: what percentage is that?
        [v, e] if off == 0 && !share(e) && unit_of(e) == unit_of(v) && any(&["percentage", "percent", "relative", "fractional"]) && gaps[1].iter().any(|w| ["accurate", "within", "uncertainty"].contains(&&w[..])) && only(&[SHARE]) => make("RelativeUncertainty", vec![quod_area::unit::quantity(Expr::call("Around", vec![inner(v).clone(), inner(e).clone()]), unit_of(v))]),
        [v] if off == 0 && words.contains(&"pi") && any(MISS) && only(&[MISS, TRUE, &["pi"]]) => make("MeasurementError", vec![v.clone(), Expr::real(std::f64::consts::PI)]),
        [v] if off == 1 && any(&["digits", "digit", "figures", "decimals", "places", "round"]) && only(&[DIGITS]) => make("RoundMeasurement", vec![v.clone()]),
        _ => None,
    }
}
const CALLS: &[&str] = &["MeasurementError", "MeasurementsAgree", "CombineMeasurements", "RepeatedMeasurement", "ToleranceStack", "InstrumentAccuracy", "RoundMeasurement", "StandardFromExpanded", "ResolutionUncertainty", "RelativeUncertainty", "MeasuringTerm"];
fn call(e: &Expr) -> &Expr { e.args_of("Findings").and_then(|r| r.first()?.args_of("Hold")?.first()).unwrap_or(e) }
pub fn is_story(e: &Expr) -> bool { call(e).head_name().is_some_and(|h| CALLS.contains(&h)) }
/// Said with all that was taken from the sentence.
pub fn said(e: &Expr) -> String {
    let e = call(e);
    let v = |k: usize| e.args().get(k).map(|x| if x.is_list() { said_list(x) } else { said_value(x) }).unwrap_or_default();
    match e.head_name().unwrap_or("") {
        "MeasurementError" => format!("the error of the measured value {} against the true value {}", v(0), v(1)),
        "MeasurementsAgree" => format!("whether {} and {} agree", v(0), v(1)),
        "CombineMeasurements" => format!("the weighted mean of {}", v(0)),
        "RepeatedMeasurement" => format!("the same thing measured several times: {}", v(0)),
        "ToleranceStack" => format!("parts in a row: {}", v(0)),
        "InstrumentAccuracy" => format!("a reading of {} with an accuracy of {} of the reading", v(0), v(1)),
        "StandardFromExpanded" => format!("the standard uncertainty from the expanded uncertainty {} with k = {}", v(0), v(1)),
        "ResolutionUncertainty" => format!("the uncertainty from steps of {}", v(0)),
        "MeasuringTerm" => "what one reading alone says about its error".into(),
        "RelativeUncertainty" => format!("the relative uncertainty of {}", v(0)),
        _ => format!("{} rounded as its error allows", v(0)),
    }
}
