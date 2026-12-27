//! Written methods, one digit in each square of the paper, and step by step: adding, taking away, multiplying, long division
//! in the forms of several countries, and the area model. The forms are those of Wikipedia, Long division, Subtraction and
//! Multiplication algorithm, read on 26 and 27 December 2026.
use crate::kit::*;
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

/// Squares of a sheet: column and row from the left and the top, and at which step something is written.
#[derive(Default)]
pub struct Sheet { pub marks: Vec<(f64, f64, String, i64)>, lines: Vec<([P; 2], i64)>, crossed: Vec<(f64, f64, i64)>, pub says: Vec<String> }
const COL: f64 = 5.0;
const ROW: f64 = 6.0;
impl Sheet {
    fn put(&mut self, col: i64, row: f64, t: impl ToString, step: i64) {
        self.marks.push((col as f64, row, t.to_string(), step));
    }
    /// A number whose last digit stands in this column.
    fn number(&mut self, last: i64, row: f64, n: i64, step: i64) {
        for (k, d) in n.to_string().chars().rev().enumerate() { self.put(last - k as i64, row, d, step) }
    }
    fn line(&mut self, a: P, b: P, step: i64) {
        self.lines.push(([a, b], step));
    }
    /// What can be read in a row from left to right.
    #[cfg(test)]
    pub fn row(&self, row: f64) -> String {
        let mut v: Vec<_> = self.marks.iter().filter(|m| m.1 == row).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.iter().map(|m| m.2.as_str()).collect()
    }
    fn draw(&self, own: Expr, step: i64) -> Picture {
        let last = self.says.len() as i64 - 1;
        let step = step.clamp(0, last);
        let ends = |f: &dyn Fn(&(f64, f64, String, i64)) -> f64| self.marks.iter().fold([f64::MAX, f64::MIN], |e, m| [e[0].min(f(m)), e[1].max(f(m))]);
        let (c, r) = (ends(&|m| m.0), ends(&|m| m.1));
        let left = 50.0 - (c[0] + c[1]) / 2.0 * COL;
        let top = (r[1] - r[0] + 1.0) * ROW + 10.0;
        let at = |col: f64, row: f64| [left + col * COL, top - (row - r[0] + 1.0) * ROW];
        let mut p = Picture::new([0.0, 100.0], [0.0, top]);
        for (l, s) in &self.lines { if *s <= step { p = p.line(l.map(|q| { let [x, y] = at(q[0] - 0.5, q[1]); [x, y + ROW - 0.6] }), "ink", 1.5); } }
        for (x, y, t, s) in &self.marks { if *s <= step { p = p.text(at(*x, *y), t.clone(), if *s == step && step > 0 { "series1" } else { "ink" }, 0); } }
        for (x, y, s) in &self.crossed { if *s <= step { let q = at(*x, *y); p = p.line([[q[0] - 1.8, q[1] - 0.4], [q[0] + 1.8, q[1] + 3.6]], "bad", 1.5); } }
        let t = &self.says[step as usize];
        p.text([50.0, 1.5], t.clone(), "ink", 0).dial("step", step, [0, last], &[own_call(own), ("Step", v())]).say(say!("Written work, step {step} of {last}: {t}", step, last, t = t.clone()))
    }
}
fn digit(n: i64, k: u32) -> i64 {
    n / 10i64.pow(k) % 10
}
fn long(n: i64) -> u32 {
    n.to_string().len() as u32
}
/// Ones, tens, ...; behind the point tenths and hundredths.
fn place(k: i64) -> String {
    let v = ["Ones", "Tens", "Hundreds", "Thousands", "Ten thousands", "Hundred thousands", "Millions", "Ten millions", "Hundred millions"];
    if k < 0 { ["Tenths", "Hundredths", "Thousandths"].get((-k - 1) as usize).map_or(format!("Place {}", -k), |s| s.to_string()) } else { v.get(k as usize).map_or(format!("Place {}", k + 1), |s| s.to_string()) }
}
/// With its point put back: 675 with two places is 6.75.
pub fn pointed(n: i64, places: u32) -> String {
    if places == 0 { return n.to_string() }
    let t = 10i64.pow(places);
    format!("{}.{:0w$}", n / t, n % t, w = places as usize)
}
/// The numbers of a task in units of the last place that is needed, and how many places that are.
pub fn scaled(v: &[Expr]) -> Option<(Vec<i64>, u32)> {
    let r = v.iter().map(Expr::as_rat).collect::<Option<Vec<_>>>()?;
    let ten = |k: u32| quod_num::Rat::from(10i64.pow(k));
    let k = (0..=3).find(|k| r.iter().all(|x| (x * &ten(*k)).is_int()))?;
    let n = r.iter().map(|x| (x * &ten(k)).num().to_i64()).collect::<Option<Vec<i64>>>()?;
    n.iter().all(|n| (0..1_000_000_000).contains(n)).then_some((n, k))
}
/// A number in its row; at least a digit before the point and all places behind it.
fn write(s: &mut Sheet, n: i64, places: u32, row: f64) {
    for k in 0..long(n).max(places + 1) { s.put(-(k as i64), row, digit(n, k), 0) }
}
fn points(s: &mut Sheet, places: u32, rows: &[f64], step: i64) {
    if places > 0 { for r in rows { s.marks.push((-(places as f64) + 0.5, *r, ".".into(), step)) } }
}
/// The carried digit is written small above the next column, as in the United States.
pub fn add(v: &[i64], places: u32) -> Sheet {
    let mut s = Sheet::default();
    let sum: i64 = v.iter().sum();
    let wide = long(sum).max(places + 1) as i64;
    for (k, n) in v.iter().enumerate() { write(&mut s, *n, places, 1.0 + k as f64) }
    let below = v.len() as f64 + 1.0;
    s.put(-wide, below - 1.0, "+", 0);
    s.line([-wide as f64, below], [1.0, below], 0);
    s.says.push(format!("{}: column by column from the right", v.iter().map(|n| pointed(*n, places)).collect::<Vec<_>>().join(" + ")));
    let mut carry = 0;
    let mut step = 0;
    for k in 0..v.iter().map(|n| long(*n)).max().unwrap_or(1).max(places + 1) {
        step += 1;
        let d: Vec<i64> = v.iter().filter(|n| k < long(**n).max(places + 1)).map(|n| digit(*n, k)).collect();
        let t = d.iter().sum::<i64>() + carry;
        let mut parts: Vec<String> = d.iter().map(|d| d.to_string()).collect();
        if carry > 0 { parts.push(format!("{carry} carried")) }
        s.put(-(k as i64), below, t % 10, step);
        let last = k + 1 == v.iter().map(|n| long(*n)).max().unwrap_or(1).max(places + 1);
        if t > 9 { if last { s.put(-(k as i64) - 1, below, t / 10, step) } else { s.put(-(k as i64) - 1, 0.0, t / 10, step) } }
        let what = if t < 10 { format!("write {t}") } else if last { format!("write {t}") } else { format!("write {}, carry {}", t % 10, t / 10) };
        s.says.push(if parts.len() == 1 { format!("{}: {what}", place(k as i64 - places as i64)) } else { format!("{}: {} = {t}, {what}", place(k as i64 - places as i64), parts.join(" + ")) });
        carry = t / 10;
    }
    points(&mut s, places, &(0..v.len()).map(|k| 1.0 + k as f64).collect::<Vec<_>>(), 0);
    points(&mut s, places, &[below], step);
    s.says.push(format!("The sum is {}", pointed(sum, places)));
    s
}
/// Taking away with changing a ten (the usual way in the United States), or with a one more below (the Austrian way).
pub fn less(a: i64, b: i64, places: u32, austrian: bool) -> Sheet {
    let mut s = Sheet::default();
    let wide = long(a).max(places + 1);
    write(&mut s, a, places, 1.0);
    write(&mut s, b, places, 2.0);
    s.put(-(wide as i64), 2.0, "-", 0);
    s.line([-(wide as f64), 3.0], [1.0, 3.0], 0);
    s.says.push(format!("{} - {}: column by column from the right", pointed(a, places), pointed(b, places)));
    let mut top: Vec<i64> = (0..wide).map(|k| digit(a, k)).collect();
    let mut changed = vec![0.0f64; wide as usize];
    let mut more = vec![0; wide as usize + 1];
    // Where the difference begins, so that no zeros stand in front
    let end = long(a - b).max(places + 1);
    for k in 0..wide as usize {
        let step = k as i64 + 1;
        let name = place(k as i64 - places as i64);
        let below = digit(b, k as u32) + more[k];
        let mut t = String::new();
        if top[k] < below {
            if austrian {
                more[k + 1] = 1;
                s.marks.push((-(k as f64) - 1.0 + 0.35, 2.45, "¹".into(), step));
                t = format!("{below} and how many make {}? ", top[k] + 10);
                top[k] += 10;
            } else {
                // The nearest digit that has something to give; the zeros on the way become nines
                let from = (k + 1..wide as usize).find(|j| top[*j] > 0).unwrap_or(k);
                for j in (k..=from).rev() {
                    s.crossed.push((-(j as f64), 1.0 - changed[j], step));
                    changed[j] += 1.0;
                    top[j] = if j == from { top[j] - 1 } else if j == k { top[j] + 10 } else { 9 };
                    s.put(-(j as i64), 1.0 - changed[j], top[j], step);
                }
                let name = |j: usize| place(j as i64 - places as i64).to_lowercase();
                // 1000 - 457: there is no ten to change, and no hundred
                t = if from == k + 1 { format!("change one of the {}, ", name(from)) } else { format!("change one of the {}, and each 0 on the way is then 9: ", name(from)) };
            }
        }
        let d = top[k] - below;
        if (k as u32) < end { s.put(-(k as i64), 3.0, d, step) }
        s.says.push(if austrian { format!("{name}: {}{} {}", if t.is_empty() { format!("{below} and how many make {}? ", top[k]) } else { t }, "write", d) } else { format!("{name}: {t}{} - {below} = {d}", top[k]) });
    }
    points(&mut s, places, &[1.0, 2.0], 0);
    points(&mut s, places, &[3.0], wide as i64);
    s.says.push(format!("The difference is {}", pointed(a - b, places)));
    s
}
pub fn times(a: i64, b: i64) -> Sheet {
    let mut s = Sheet::default();
    let n = long(b);
    let wide = long(a * b).max(long(a)) as i64;
    s.number(0, 1.0, a, 0);
    s.number(0, 2.0, b, 0);
    s.put(-wide, 2.0, "×", 0);
    s.line([-wide as f64, 3.0], [1.0, 3.0], 0);
    s.says.push(format!("{a} × {b}: one digit of {b} after the other"));
    for k in 0..n {
        let d = digit(b, k) * 10i64.pow(k);
        s.number(0, 3.0 + k as f64, a * d, k as i64 + 1);
        s.says.push(format!("{}: {a} × {d} = {}", place(k as i64), a * d));
    }
    if n > 1 {
        let r = 3.0 + n as f64;
        s.put(-wide, r - 1.0, "+", n as i64);
        s.line([-wide as f64, r], [1.0, r], n as i64);
        s.number(0, r, a * b, n as i64 + 1);
        s.says.push(format!("Add the rows: {}", a * b));
    } else { s.says.push(format!("The product is {}", a * b)) }
    s
}
/// Name, the words for it, and where it is written so.
pub const FORMS: [(&str, &str, &str); 4] = [
    ("English", "english|american|us|usa|uk|british|english form|anglo american|the english|the british|americans|the americans|america|england", "the form of English-speaking countries, also used in China, Japan, Korea and India: the quotient above, the divisor on the left"),
    ("German", "german|germany|austrian|austria|swiss|switzerland|polish|danish|norwegian|german form|germans|the germans|austrians|the swiss", "the form of Germany, Austria and Switzerland, and also of Denmark, Norway, Poland and others: written as an equation"),
    ("French", "french|france|french form|italian|italy|spanish|spain|russian|russia|portuguese|the french|italians|the italians|russians|the spanish", "the form of France, and much the same in Spain, Italy, Portugal and Russia: the divisor on the right of a bar, the quotient under it"),
    ("Mexican", "mexican|mexico|mexican form|mexicans|the mexicans", "the form of Mexico: as in English-speaking countries, but only what is left over is written"),
];
/// The steps of the division: after which digit, what is divided, the digit of the quotient, and the rest.
pub fn division(a: i64, b: i64, places: u32) -> Vec<(usize, i64, i64, i64)> {
    let all = format!("{a}{}", "0".repeat(places as usize));
    let whole = a.to_string().len();
    let (mut rest, mut v) = (0, vec![]);
    for (k, c) in all.bytes().enumerate() {
        // With no rest left nothing more is written behind the point
        if k >= whole && rest == 0 { break }
        let now = rest * 10 + i64::from(c - b'0');
        rest = now % b;
        if now >= b || !v.is_empty() || k + 1 >= whole { v.push((k, now, now / b, rest)) }
    }
    v
}
pub fn quotient(a: i64, b: i64, places: u32) -> (String, i64) {
    let v = division(a, b, places);
    let whole = a.to_string().len();
    let mut t = String::new();
    for (k, _, q, _) in &v { if *k == whole { t.push('.') } t += &q.to_string(); }
    (t, v.last().map_or(0, |s| s.3))
}
pub fn divide(a: i64, b: i64, places: u32, form: &str) -> Sheet {
    let mut s = Sheet::default();
    let v = division(a, b, places);
    let whole = a.to_string().len();
    let n = a.to_string().len() as i64;
    let w = b.to_string().len() as i64;
    let used = v.last().map_or(n, |s| s.0 as i64 + 1).max(n);
    s.number(n - 1, 1.0, a, 0);
    // Where the quotient begins, and how it is laid out
    let q0: Option<i64> = match form {
        "German" => { s.put(n, 1.0, ":", 0); s.number(n + w, 1.0, b, 0); s.put(n + w + 1, 1.0, "=", 0); Some(n + w + 2) }
        "French" => { let x = used + 1; s.number(x + w - 1, 1.0, b, 0); s.line([x as f64 - 0.4, 1.0], [x as f64 - 0.4, 2.0 + 2.0 * v.len() as f64], 0); s.line([x as f64 - 0.4, 2.0], [(x + w.max(v.len() as i64 + 1)) as f64, 2.0], 0); Some(x) }
        _ => { s.number(-2, 1.0, b, 0); s.marks.push((-1.0, 1.0, ")".into(), 0)); s.line([-0.6, 1.0], [used as f64, 1.0], 0); None }
    };
    let quiet = form == "Mexican";
    let comma = if form == "German" || form == "French" { "," } else { "." };
    s.says.push(format!("{a} divided by {b}"));
    let (mut row, mut dot) = (2.0, 0.0);
    for (i, (k, now, q, rest)) in v.iter().enumerate() {
        let step = i as i64 + 1;
        let col = *k as i64;
        if *k == whole {
            // The point in the quotient, and a zero that is brought down
            match q0 { Some(x) => { s.marks.push(((x + i as i64) as f64, 2.0 - f64::from(u8::from(form == "German")), comma.into(), step)); dot = 1.0; } None => s.marks.push((*k as f64 - 0.5, 0.0, comma.into(), step)) }
        }
        match q0 { Some(x) => s.marks.push((x as f64 + i as f64 + dot, if form == "German" { 1.0 } else { 2.0 }, q.to_string(), step)), None => s.put(col, 0.0, q, step) }
        let more = v.get(i + 1);
        if !quiet {
            s.number(col, row, q * b, step);
            s.put(col - (q * b).to_string().len() as i64, row, "-", step);
            row += 1.0;
            s.line([(col + 1 - now.to_string().len() as i64) as f64, row], [(col + 1) as f64, row], step);
        }
        s.number(col, row, *rest, step);
        // The next digit is brought down beside the rest
        if let Some((j, _, _, _)) = more { let d = if *j < whole { a.to_string().as_bytes()[*j] - b'0' } else { 0 }; s.put(*j as i64, row, d, step) }
        row += 1.0;
        s.says.push(format!("{now} : {b} = {q}, because {q} × {b} = {}. Left over: {rest}", q * b));
    }
    let (q, r) = quotient(a, b, places);
    s.says.push(if r == 0 { format!("{a} : {b} = {q}") } else if q.contains('.') { format!("{a} : {b} = {q}..., the division goes on") } else { format!("{a} : {b} = {q}, remainder {r}") });
    s
}
/// Short division, for a small divisor: the quotient above, and what is left over small in front of the next digit.
pub fn short(a: i64, b: i64) -> Sheet {
    let mut s = Sheet::default();
    let v = division(a, b, 0);
    let digits = a.to_string();
    s.number(digits.len() as i64 - 1, 1.0, a, 0);
    s.number(-2, 1.0, b, 0);
    s.marks.push((-1.0, 1.0, ")".into(), 0));
    s.line([-0.6, 1.0], [digits.len() as f64, 1.0], 0);
    s.says.push(format!("{a} divided by {b}"));
    for (i, (k, now, q, rest)) in v.iter().enumerate() {
        let step = i as i64 + 1;
        s.put(*k as i64, 0.0, q, step);
        let small: String = rest.to_string().bytes().map(|d| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][usize::from(d - b'0')]).collect();
        if *rest > 0 && k + 1 < digits.len() { s.marks.push((*k as f64 + 0.55, 0.75, small, step)) }
        let first = if i == 0 && *k > 0 { format!("{b} does not go into {}. ", &digits[..*k]) } else { String::new() };
        s.says.push(format!("{first}{b} goes into {now} {}, {}", match q { 1 => "once".into(), q => format!("{q} times") }, if *rest > 0 { format!("{rest} left over") } else { "nothing left over".into() }));
    }
    let (q, r) = (a / b, a % b);
    s.says.push(if r == 0 { format!("{a} : {b} = {q}") } else { format!("{a} : {b} = {q}, remainder {r}") });
    s
}

// ---------- the area model ----------
/// 23 as 20 and 3; a 0 has no part.
pub fn split(n: i64) -> Vec<i64> {
    (0..long(n)).rev().map(|k| digit(n, k) * 10i64.pow(k)).filter(|x| *x > 0).collect()
}
pub fn area(a: i64, b: i64) -> Picture {
    let (across, down) = (split(b), split(a));
    let (left, wide, high) = (20.0, 76.0 / across.len() as f64, 16.0);
    let top = down.len() as f64 * high + 20.0;
    let mut p = Picture::new([0.0, 100.0], [0.0, top]);
    let mut parts = vec![];
    for (j, y) in down.iter().enumerate() {
        let y0 = top - 6.0 - (j + 1) as f64 * high;
        p = p.text([left - 2.0, y0 + high / 2.0 - 1.5], y.to_string(), "ink", -1);
        for (i, x) in across.iter().enumerate() {
            let x0 = left + i as f64 * wide;
            parts.push((x * y).to_string());
            p = p.area([[x0, y0], [x0 + wide, y0], [x0 + wide, y0 + high], [x0, y0 + high]], ["tint1", "tint2", "tint3", "tint4"][(i + j) % 4]).frame([x0, y0], [x0 + wide, y0 + high], 1.5).name("part", parts.len(), say!("{y} × {x} = {z}", y, x, z = x * y)).text([x0 + wide / 2.0, y0 + high / 2.0 - 1.5], (x * y).to_string(), "ink", 0);
        }
    }
    for (i, x) in across.iter().enumerate() { p = p.text([left + (i as f64 + 0.5) * wide, top - 4.5], x.to_string(), "ink", 0); }
    let sum = parts.join(" + ");
    // Two lines, because nine parts are long
    p = p.text([50.0, 7.5], format!("{a} × {b} = {}", a * b), "ink", 0);
    if parts.len() > 1 { p = p.text([50.0, 1.5], if sum.len() < 46 { format!("= {sum}") } else { "= all parts together".into() }, "ink", 0); }
    if parts.len() == 1 { return p.say(say!("An area of {a} rows with {b} in each: {a} × {b} = {n}", a, b, n = a * b)) }
    p.say(say!("An area cut into parts: {a} × {b} = {sum} = {n}", a, b, sum, n = a * b))
}

// ---------- calls ----------
pub fn show_add(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let v: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    match scaled(&v) { Some((n, k)) if (2..=6).contains(&n.len()) => Ok(Out::Done(add(&n, k).draw(call("ColumnSum", a[..1].to_vec()), a[1].as_i64().unwrap_or(99)).done())), _ => cx.refuse(No::Unsupported, "Written adding takes 2 to 6 numbers that are not below 0, with at most three places behind the point") }
}
pub fn show_less(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let Some((n, k)) = scaled(&a[..2]) else { return cx.refuse(No::Unsupported, "Written taking away needs two numbers that are not below 0, with at most three places behind the point") };
    if n[0] < n[1] { return cx.refuse(No::Input, say!("The upper number is the smaller one. Write {b} - {a} and put a minus in front of the result", a = &a[0], b = &a[1])) }
    let form = a[3].as_str() == Some("Austrian");
    cx.note(if form { "The Austrian way, which some European schools use: nothing is changed in the upper number, and the next lower digit counts one more" } else { "The usual way in the United States: one of the next place is changed into ten (regrouping, or borrowing). Form -> \"Austrian\" shows the other one" });
    Ok(Out::Done(less(n[0], n[1], k, form).draw(call("ColumnDifference", vec![a[0].clone(), a[1].clone(), option("Form", &a[3])]), a[2].as_i64().unwrap_or(99)).done()))
}
pub fn show_times(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let of = |e: &Expr, most: i64| e.as_i64().filter(|n| (0..most).contains(n));
    let (Some(x), Some(y)) = (of(&a[0], 1_000_000), of(&a[1], 10_000)) else { return cx.refuse(No::Unsupported, "Written multiplying takes whole numbers: the first below a million, the second below 10000") };
    cx.note("One row for each digit of the second number, the ones first, as in the United States. What is carried is kept in mind and not written");
    Ok(Out::Done(times(x, y).draw(call("LongMultiplication", a[..2].to_vec()), a[2].as_i64().unwrap_or(99)).done()))
}
pub fn show_division(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    if a[1].is_int(0) { return cx.refuse(No::Undefined, "Nothing can be divided by 0") }
    let of = |e: &Expr, most: i64| e.as_i64().filter(|n| (0..most).contains(n));
    let (Some(x), Some(y)) = (of(&a[0], 10_000_000), of(&a[1], 10_000)) else { return cx.refuse(No::Unsupported, "Long division is drawn for whole numbers: the first below ten million, the second below 10000") };
    let Some(places) = a[4].as_i64().filter(|p| (0..=4).contains(p)) else { return cx.refuse(No::Input, "Places is from 0 to 4") };
    let form = a[3].as_str().unwrap_or("English");
    if let Some(f) = FORMS.iter().find(|f| f.0 == form) { cx.note(say!("This is {what}. Other forms: {names}", what = f.2, names = FORMS.iter().filter(|f| f.0 != form).map(|f| f.0).collect::<Vec<_>>().join(", "))) }
    Ok(Out::Done(divide(x, y, places as u32, form).draw(call("LongDivisionSteps", vec![a[0].clone(), a[1].clone(), option("Form", &a[3]), option("Places", &a[4])]), a[2].as_i64().unwrap_or(99)).done()))
}
/// `WrittenDivision[845, 6]`: the answer in words, beside the pictures of the way there.
pub fn divided(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].is_int(0) { return cx.refuse(No::Undefined, "Nothing can be divided by 0") }
    let (Some(x), Some(y)) = (a[0].as_i64().filter(|n| *n >= 0), a[1].as_i64().filter(|n| *n > 0)) else { return cx.refuse(No::Unsupported, "Long division is shown for whole numbers from 0 on") };
    let (q, r) = (x / y, x % y);
    if r > 0 { cx.note(say!("{x} = {y} × {q} + {r}", x, y, q, r)) }
    Ok(Out::Done(Expr::str(if r == 0 { q.to_string() } else { format!("{q}, remainder {r}") })))
}
pub fn show_short(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    if a[1].is_int(0) { return cx.refuse(No::Undefined, "Nothing can be divided by 0") }
    let of = |e: &Expr, most: i64| e.as_i64().filter(|n| (0..=most).contains(n));
    let (Some(x), Some(y)) = (of(&a[0], 9_999_999), of(&a[1], 12)) else { return cx.refuse(No::Unsupported, "Short division is for dividing by 1 to 12, a number below ten million. LongDivisionSteps divides by larger ones") };
    cx.note("What is left over stands small in front of the next digit. Long division writes the same steps out below each other");
    Ok(Out::Done(short(x, y).draw(call("ShortDivision", a[..2].to_vec()), a[2].as_i64().unwrap_or(99)).done()))
}
pub fn show_area(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let of = |e: &Expr| e.as_i64().filter(|n| (1..10_000).contains(n));
    let (Some(x), Some(y)) = (of(&a[0]), of(&a[1])) else { return cx.refuse(No::Unsupported, "The area model takes whole numbers from 1 to 9999") };
    cx.note("Each number is cut into its thousands, hundreds, tens and ones. The parts are not drawn to scale");
    Ok(Out::Done(area(x, y).done()))
}
pub fn is_form(e: &Expr) -> bool {
    FORMS.iter().any(|f| Some(f.0) == e.as_str())
}
pub fn form(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    FORMS.iter().find(|f| f.1.split('|').any(|w| w == t)).map(|f| Expr::str(f.0))
}
/// `WrittenPicture["34 x 27"]`
pub fn typed(cx: &mut Cx, a: &[Expr]) -> R {
    let t = fold(a[0].as_str().unwrap_or("").trim());
    if let Some(v) = sum(&t) { return Ok(Out::Eval(call("ColumnSum", vec![v]))) }
    let n = t.replace(['×', '*', '·'], "x").split('x').map(|p| p.trim().parse::<i64>().ok().filter(|n| *n >= 0)).collect::<Option<Vec<_>>>();
    match n.as_deref() { Some([x, y]) => Ok(Out::Eval(call("LongMultiplication", vec![int(*x), int(*y)]))), _ => cx.refuse(No::Input, "This draws a sum or a product of two whole numbers, such as 345 + 678 or 34 x 27") }
}
/// 457 + 268, 4.75 + 2.9 + 1, or one below the other
pub fn sum(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(" and ", "+").replace(" plus ", "+");
    // 3,4 + 1,75 has decimal commas; 1,234 + 567 has groups of three
    let comma = !t.contains('.') && t.split('+').any(|p| p.trim().split_once(',').is_some_and(|(a, b)| !a.is_empty() && a.len() < 10 && b.len() != 3 && !b.contains(',')));
    let groups = |p: &str| p.trim().split('.').next().is_some_and(|w| { let mut v = w.split(','); v.next().is_some_and(|f| (1..=3).contains(&f.len())) && v.all(|g| g.len() == 3 && g.bytes().all(|b| b.is_ascii_digit())) });
    let t = if comma { t.replace(',', ".") } else if t.split('+').all(|p| !p.contains(',') || groups(p)) { t.replace(',', "") } else { t };
    let v = t.split('+').map(|p| quod_area::unit::exact(p.trim())).collect::<Option<Vec<_>>>()?;
    let e = list(v);
    is_sum(&e).then_some(e)
}
pub fn is_sum(e: &Expr) -> bool {
    e.is_list() && (2..=6).contains(&e.len()) && scaled(&(0..e.len()).filter_map(|k| e.at(k)).collect::<Vec<_>>()).is_some()
}
pub fn said_sum(e: &Expr) -> String {
    (0..e.len()).filter_map(|k| e.at(k)).map(|x| quod_area::draw::num(&x).map_or(x.to_string(), |n| n.to_string())).collect::<Vec<_>>().join(" + ")
}
