//! Matrices worked out by hand, and vectors.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use crate::Brain;
use quod_check as check;
use quod_engine::arith::{add, div, i, mul, neg, s, sqrt, sub};
use quod_engine::{discrete, numeric};
use quod_expr::Expr;

const AREA: &str = "linear algebra";
type Mat = Vec<Vec<Expr>>;
fn show(m: &Mat) -> Expr {
    discrete::from_matrix(m)
}
/// {{1, 2}, {3, 4}}, [[1,2],[3,4]], [1 2; 3 4], ((1,2),(3,4))
fn matrix(t: &str) -> Option<Mat> {
    let mut t = t.trim().trim_start_matches("the ").trim_start_matches("matrix ").trim().to_string();
    if t.starts_with('[') && t.ends_with(']') && !t[1..].contains('[') {
        // rows end with semicolons
        let rows: Vec<String> = t[1..t.len() - 1].split(';').map(|r| {
            let c: Vec<&str> = if r.contains(',') { r.split(',').collect() } else { r.split_whitespace().collect() };
            format!("{{{}}}", c.join(","))
        }).collect();
        if rows.len() < 2 {
            return None;
        }
        t = format!("{{{}}}", rows.join(","));
    }
    if t.starts_with("[[") || t.starts_with("[ [") || t.starts_with("((") {
        t = t.replace(['[', '('], "{").replace([']', ')'], "}");
    }
    let e = quod_expr::parse_math(&t).ok()?;
    let m = discrete::matrix(&undecimal(&e))?;
    (!m.is_empty() && m.len() <= 8 && m[0].len() <= 9 && m.iter().all(|r| r.len() == m[0].len())).then(|| m.iter().map(|r| r.iter().map(neat).collect()).collect())
}
fn vector(t: &str) -> Option<Vec<Expr>> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("vectors ").trim_start_matches("vector ").trim();
    let open = t.chars().next()?;
    if !matches!(open, '(' | '{' | '[' | '<' | '⟨') || t.chars().nth(1).is_some_and(|c| matches!(c, '(' | '{' | '[')) {
        // 3i + 4j - k
        let e = quod_expr::parse_math(&t.replace('i', " a").replace('j', " b").replace('k', " c")).ok()?;
        let u = [s("a"), s("b"), s("c")];
        if !t.contains(['i', 'j', 'k']) || t.contains(['a', 'b', 'c']) || e.variables().iter().any(|v| !u.contains(v)) {
            return None;
        }
        let part = |k: usize| neat(&u.iter().enumerate().fold(e.clone(), |e, (j, v)| quod_engine::arith::subst(&e, v, &i((j == k) as i64))));
        let flat = u.iter().fold(e.clone(), |e, v| quod_engine::arith::subst(&e, v, &i(0)));
        if !neat(&flat).is_int(0) || e.any(&mut |t| t.head_name() == Some("Power")) {
            return None;
        }
        let mut v = vec![part(0), part(1), part(2)];
        if !t.contains('k') {
            v.pop();
        }
        return Some(v);
    }
    let v: Vec<Expr> = parts(t.trim_matches(['(', ')', '{', '}', '[', ']', '<', '>', '⟨', '⟩'])).iter().map(|c| math(c).map(|c| neat(&c))).collect::<Option<_>>()?;
    (v.len() >= 2 && v.iter().all(|e| !e.is_list())).then_some(v)
}
fn result(read: String, title: &str, m: &Expr, g: Grade, why: &str) -> Found {
    let mut p = Found::new(AREA, read).answer(title, vec![Piece::from(m)], g, why);
    p.answer.as_mut().unwrap().value = Some(m.clone());
    p
}
fn graded(p: Option<check::Proof>, why: &'static str) -> (Grade, &'static str) {
    p.map_or((Grade::EXACT, "Exact arithmetic, step by step"), |p| (Grade::proved(&p), why))
}
/// Gauss-Jordan elimination with every row operation written down.
fn eliminate(m: &Mat, pivots: usize) -> (Mat, Vec<usize>, Vec<Step>) {
    let mut m = m.clone();
    let mut at = vec![];
    let mut steps = vec![];
    let mut r = 0;
    for c in 0..pivots {
        let Some(p) = (r..m.len()).find(|k| !m[*k][c].is_int(0)) else { continue };
        if p != r {
            m.swap(p, r);
            steps.push(Step::new(format!("Swap rows {} and {}", r + 1, p + 1), &show(&m)));
        }
        let lead = m[r][c].clone();
        if !lead.is_int(1) {
            m[r] = m[r].iter().map(|e| neat(&div(e, &lead))).collect();
            steps.push(Step::new(format!("Divide row {} by {lead}", r + 1), &show(&m)));
        }
        let mut done = vec![];
        for k in 0..m.len() {
            if k != r && !m[k][c].is_int(0) {
                let f = m[k][c].clone();
                m[k] = m[k].iter().zip(&m[r]).map(|(a, b)| neat(&sub(a, &mul(&f, b)))).collect();
                done.push(format!("{f} times row {} from row {}", r + 1, k + 1));
            }
        }
        if !done.is_empty() {
            steps.push(Step::new(format!("Take {}", done.join(", ")), &show(&m)));
        }
        at.push(c);
        r += 1;
        if r == m.len() {
            break;
        }
    }
    (m, at, steps)
}
fn determinant_steps(m: &Mat, d: &Expr) -> Vec<Step> {
    match m.len() {
        2 => {
            let factor = |e: &Expr| if e.args().is_empty() && !e.to_string().starts_with('-') { e.to_string() } else { format!("({e})") };
            vec![Step::new("Main diagonal minus the other one", format!("{} * {} - {} * {} = {d}", factor(&m[0][0]), factor(&m[1][1]), factor(&m[0][1]), factor(&m[1][0])))]
        }
        3 => {
            let minor = |c: usize| { let k: Vec<usize> = (0..3).filter(|j| *j != c).collect(); (m[1][k[0]].clone(), m[2][k[1]].clone(), m[1][k[1]].clone(), m[2][k[0]].clone()) };
            let mut v = vec![];
            for c in 0..3 {
                let (a, b, p, q) = minor(c);
                let x = neat(&sub(&mul(&a, &b), &mul(&p, &q)));
                v.push(Step::new(format!("Cross out row 1 and column {}: ({a})*({b}) - ({p})*({q})", c + 1), &x));
            }
            let x: Vec<Expr> = (0..3).map(|c| { let (a, b, p, q) = minor(c); neat(&sub(&mul(&a, &b), &mul(&p, &q))) }).collect();
            v.push(Step::new("Along the first row, with signs + - +", format!("({})*({}) - ({})*({}) + ({})*({}) = {d}", m[0][0], x[0], m[0][1], x[1], m[0][2], x[2])));
            v
        }
        _ => vec![],
    }
}
fn matrices(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    if let Some(r) = try_fit(t, &["for (which|what) (which|what) (value|values) (of) * (does|do|is|has) (the) (matrix) * (is|be|has|have) (not|no|an) singular|invertible|inverse", "(find) (the) (value|values) (of) * for which (the) (matrix) * is|has (not|no|an) singular|invertible|inverse"], |c| {
        let k = math(c[0]).filter(|k| k.as_sym().is_some())?;
        let m = matrix(c[1])?;
        if m.len() != m[0].len() || Expr::list(m.iter().flatten().cloned().collect()).variables() != [k.clone()] {
            return None;
        }
        let d = neat(&quod_engine::simplify::expand(&discrete::det(&m)?));
        let singular = has_word(t, &["singular", "not", "no"]);
        if d.is_int(0) {
            let f = Found::new(AREA, format!("the {k} for which {} has {} inverse", show(&m), if singular { "no" } else { "an" })).answer("Values", vec![format!("{} {k}", if singular { "every" } else { "no" }).into()], Grade::EXACT, "The determinant is zero whatever the letter is");
            return Some(Ok(f.steps(vec![Step::new("A matrix has no inverse when its determinant is zero", format!("det = {d}"))])));
        }
        let f = brain.answer(&Expr::call("Solve", vec![equals(&d, &i(0)), k.clone()])).ok()?;
        let mut f = crate::adapt::from_engine(f, AREA, None);
        f.answer.as_ref()?;
        f.reading.text = format!("the {k} for which {} has no inverse", show(&m));
        f.reading.math = None;
        f.subjects.clear();
        f.cards.clear();
        f.code = None;
        if !singular {
            // The question is about all the others
            let a = f.answer.as_mut()?;
            let v = a.lines.iter().map(|l| l.math.as_ref().and_then(|m| m.args_of("Equal")).map(|x| Piece::from(&Expr::call("Unequal", x.to_vec())))).collect::<Option<Vec<_>>>()?;
            (a.value, a.decimal) = (None, None);
            a.lines = if let [_] = v[..] { v } else { vec![v.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(" and ").into()] };
            f.reading.text = format!("the {k} for which {} has an inverse", show(&m));
        }
        let f = f.steps(vec![Step::new("A matrix has no inverse when its determinant is zero", equals(&d, &i(0))), Step::words(format!("Solve that for {k}"))]);
        Some(Ok(f))
    }) {
        return Some(r);
    }
    let square = |m: &Mat| m.len() == m[0].len();
    let sq = |m: Mat, what: &str| -> Result<Mat, String> { if square(&m) { Ok(m) } else { Err(format!("Only square matrices have {what}; this one has {} rows and {} columns", m.len(), m[0].len())) } };
    if let Some(r) = try_fit(t, &["(what|find|calculate|compute) (is) (the) determinant|det of|for (the) (matrix) *", "(what|find|calculate|compute) (is) (the) determinant|det *"], |c| {
        let m = match sq(matrix(c[0].trim_start_matches("of "))?, "a determinant") {
            Ok(m) => m,
            Err(e) => return Some(Err(e)),
        };
        let d = neat(&discrete::det(&m)?);
        let (g, why) = graded(check::determinant(&m, &d), "The checker worked the determinant out by a second method and got the same");
        let p = result(format!("determinant of {}", show(&m)), "Determinant", &d, g, why).code(format!("Det[{}]", show(&m)));
        let p = p.steps(determinant_steps(&m, &d));
        Some(Ok(if d.variables().is_empty() { p.note(if d.is_int(0) { "The determinant is zero, so the matrix has no inverse." } else { "The determinant is not zero, so the matrix has an inverse." }) } else { p }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate|compute) (is) (the) inverse of|for (the) (matrix) *", "(find|invert) (the) (matrix) * inverse", "invert (the) (matrix) *"], |c| {
        let m = match sq(matrix(c[0])?, "an inverse") {
            Ok(m) => m,
            Err(e) => return Some(Err(e)),
        };
        let n = m.len();
        let Some(v) = discrete::inverse(&m) else { return Some(Err("This matrix has no inverse, because its determinant is zero".into())) };
        let v: Mat = v.iter().map(|r| r.iter().map(neat).collect()).collect();
        let (g, why) = graded(check::inverse(&m, &v), "The checker multiplied the two matrices and got the identity");
        let mut p = result(format!("inverse of {}", show(&m)), "Inverse matrix", &show(&v), g, why).code(format!("Inverse[{}]", show(&m)));
        if m.iter().flatten().all(|e| e.variables().is_empty()) && n <= 4 {
            let wide: Mat = m.iter().enumerate().map(|(r, row)| row.iter().cloned().chain((0..n).map(|c| i((c == r) as i64))).collect()).collect();
            let (_, _, mut steps) = eliminate(&wide, n);
            steps.insert(0, Step::new("Write the identity matrix beside it", &show(&wide)));
            steps.push(Step::words("The left half is now the identity, and the right half is the inverse"));
            p = p.steps(steps);
        }
        Some(Ok(p))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|put|calculate) (is) (the) rref|(reduced)-row-echelon form|of (of) (the) (matrix) *", "rref (of) (the) (matrix) *", "(find) (the) (reduced) row echelon form of (the) (matrix) *", "row reduce (the) (matrix) *", "(find) (the) reduced row echelon form (of) *"], |c| {
        let m = matrix(c[0])?;
        let (r, at, steps) = eliminate(&m, m[0].len());
        Some(Ok(result(format!("reduced row echelon form of {}", show(&m)), "Reduced row echelon form", &show(&r), Grade::EXACT, "Gauss-Jordan elimination in exact arithmetic").steps(steps).rows("properties", "What it shows", vec![Row::new("Rank", at.len().to_string(), Grade::EXACT)])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is|are) (the) (rank) (and) nullity of|for (the) (matrix) *", "(what|find) (is|are) (the) nullity and rank of|for (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        let (_, at, steps) = eliminate(&m, m[0].len());
        let (r, n) = (at.len(), m[0].len() - at.len());
        let mut f = result(format!("rank and nullity of {}", show(&m)), "Rank and nullity", &i(n as i64), Grade::EXACT, "The number of leading ones after elimination in exact arithmetic, and the number of columns without one").steps(steps);
        f.answer.as_mut()?.lines = vec![format!("rank = {r}").into(), format!("nullity = {n}").into()];
        if !has_word(t, &["rank"]) {
            f.answer.as_mut()?.lines.reverse();
        }
        Some(Ok(f))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) rank of|for (the) (matrix) *", "(what|find) (is) (the) rank|trace|transpose *", "(what|find) (is) (the) trace of (the) (matrix) *", "(what|find) (is) (the) transpose of (the) (matrix) *", "(what|find) (is) (the) null space|nullspace|kernel of (the) (matrix) *", "transpose (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        let name = show(&m);
        if has_word(t, &["rank"]) {
            let (_, at, steps) = eliminate(&m, m[0].len());
            return Some(Ok(result(format!("rank of {name}"), "Rank", &i(at.len() as i64), Grade::EXACT, "The number of leading ones after elimination in exact arithmetic").steps(steps)));
        }
        if has_word(t, &["trace"]) {
            let m = match sq(m, "a trace") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            return Some(Ok(result(format!("trace of {name}"), "Trace", &neat(&Expr::call("Plus", (0..m.len()).map(|k| m[k][k].clone()).collect())), Grade::EXACT, "The sum of the main diagonal")));
        }
        if has_word(t, &["transpose"]) {
            return Some(Ok(result(format!("transpose of {name}"), "Transpose", &show(&discrete::transpose(&m)), Grade::EXACT, "Rows and columns change places")));
        }
        let v = discrete::null_space(&m);
        Some(Ok(if v.is_empty() { Found::new(AREA, format!("null space of {name}")).answer("Null space", vec!["only the zero vector".into()], Grade::EXACT, "Elimination leaves no free unknown") } else { result(format!("null space of {name}"), "Null space", &show(&v), Grade::EXACT, "One basis vector for each free unknown after elimination").as_usual("Each row is one vector of a basis") }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate) (are|is) (the) eigenvalues|eigenvalue (and) (eigenvectors) of|for (the) (matrix) *", "(what|find|calculate) (are|is) (the) eigenvectors|eigenvector (and) (eigenvalues) of|for (the) (matrix) *", "(what|find|calculate) (is) (the) characteristic polynomial of|for (the) (matrix) *"], |c| {
        let m = match sq(matrix(c[0])?, "eigenvalues") {
            Ok(m) => m,
            Err(e) => return Some(Err(e)),
        };
        let l = s("lambda");
        let p = discrete::char_poly(&m, &l);
        let name = show(&m);
        if has_word(t, &["characteristic"]) {
            // The form that starts with a plain power, as most books write it
            let e = quod_engine::simplify::expand(&p);
            let e = if m.len() % 2 == 1 { quod_engine::simplify::expand(&neg(&e)) } else { e };
            let mut terms: Vec<(i64, Expr)> = vec![];
            let mut rest = e.clone();
            for k in 0..=m.len() as i64 {
                let c = neat(&quod_engine::arith::subst(&rest, &l, &i(0)));
                rest = neat(&quod_engine::simplify::expand(&div(&sub(&rest, &c), &l)));
                terms.push((k, c));
            }
            let line = terms.iter().rev().filter(|t| !t.1.is_int(0)).enumerate().map(|(j, (k, c))| {
                let below = c.to_string().starts_with('-') && c.args_of("Plus").is_none();
                let size = if below { neat(&neg(c)) } else { c.clone() };
                let size = if size.args_of("Plus").is_some() { format!("({size})") } else { size.to_string() };
                let p = match k { 0 => String::new(), 1 => "lambda".into(), k => format!("lambda^{k}") };
                let body = if p.is_empty() { size } else if size == "1" { p } else { format!("{size} {p}") };
                match (j, below) { (0, false) => body, (0, true) => format!("-{body}"), (_, true) => format!(" - {body}"), _ => format!(" + {body}") }
            }).collect::<String>();
            let mut f = result(format!("characteristic polynomial of {name}"), "Characteristic polynomial", &e, Grade::EXACT, "The determinant of lambda times the identity minus the matrix");
            f.answer.as_mut()?.lines = vec![line.into()];
            return Some(Ok(f.note("Some books take the matrix minus lambda times the identity instead, which changes all signs for a matrix with an odd number of rows.")));
        }
        let a = match brain.answer(&call("Eigenvalues", &[&show(&m)])) {
            Ok(a) => a,
            Err(e) => return Some(Err(e)),
        };
        let v = a.result.clone()?;
        let list = v.args_of("List")?.to_vec();
        let mut f = crate::adapt::from_engine(a, AREA, None);
        f.reading.text = format!("eigenvalues of {name}");
        f.subjects.clear();
        let mut seen: Vec<Expr> = vec![];
        let mut rows = vec![];
        for e in &list {
            if seen.contains(e) || list.len() > 6 {
                continue;
            }
            seen.push(e.clone());
            let shift: Mat = m.iter().enumerate().map(|(r, row)| row.iter().enumerate().map(|(c, x)| if r == c { neat(&sub(x, e)) } else { x.clone() }).collect()).collect();
            for w in discrete::null_space(&shift) {
                rows.push(vec![e.to_string(), point(&w.iter().map(neat).collect::<Vec<_>>())]);
            }
        }
        if has_word(t, &["eigenvectors", "eigenvector"]) && !rows.is_empty() {
            let ans = f.answer.as_mut()?;
            ans.lines = rows.iter().map(|r| Piece::from(format!("{} for the eigenvalue {}", r[1], r[0]))).collect();
            ans.title = "Eigenvectors".into();
            ans.grade = Grade::EXACT;
            ans.reason = "Each vector solves (A - lambda I) v = 0, by elimination in exact arithmetic".into();
            ans.decimal = None;
        }
        Some(Ok(f.steps(vec![Step::new("The determinant of the matrix minus lambda times the identity", equals(&quod_engine::simplify::expand(&p), &i(0))), Step::new("Its solutions are the eigenvalues", &v)]).table("Eigenvectors", &["eigenvalue", "vector"], rows)))
    }) {
        return Some(r);
    }
    try_fit(t, &["(what|find|calculate|multiply) (is) (the) (product) (of) (the) (matrices|matrix) * times|by|and|* *", "(what|find|calculate) (is) * times|* *", "add (the) (matrices) * and|plus|to *", "(what|find|calculate) (is) * plus|+|minus|- *"], |c| {
        // The star of a pattern stands for text, so a times sign is looked for by hand
        let (a, b) = (c.first()?, c.get(1)?);
        let trim = |t: &str| t.trim().trim_end_matches('*').trim().to_string();
        let (m, n) = (matrix(&trim(a))?, matrix(b.trim_start_matches('*').trim())?);
        operate(t, &m, &n)
    })
    .or_else(|| {
        // {{1,2},{3,4}} * {{5,6},{7,8}} without spaces
        let k = t.char_indices().find(|(k, c)| matches!(c, '*' | '+' | '-' | '.' | '×' | '·') && t[..*k].trim_end().ends_with(['}', ']', ')']) && t[k + c.len_utf8()..].trim_start().starts_with(['{', '[', '(']) && matrix(&t[..*k]).is_some())?;
        let (m, n) = (matrix(&t[..k.0])?, matrix(&t[k.0 + k.1.len_utf8()..])?);
        operate(match k.1 { '+' => "plus", '-' => "minus", _ => "times" }, &m, &n)
    })
}
// ---------- powers and decompositions ----------
fn by(a: &Mat, b: &Mat) -> Option<Mat> {
    Some(discrete::dot(a, b)?.iter().map(|r| r.iter().map(neat).collect()).collect())
}
fn same(a: &Mat, b: &Mat) -> bool {
    a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| neat(&quod_engine::simplify::expand(&sub(x, y))).is_int(0) || check::prove_equal(x, y))
}
fn numbers(m: &Mat) -> bool {
    m.iter().flatten().all(|e| e.variables().is_empty())
}
/// Eigenvalues with as many independent vectors as there are: the columns of P, and the diagonal
fn eigen(m: &Mat, brain: &mut dyn Brain) -> Option<(Mat, Vec<Expr>)> {
    let v = brain.answer(&call("Eigenvalues", &[&show(m)])).ok()?.result?;
    let mut seen: Vec<Expr> = vec![];
    let (mut cols, mut d) = (vec![], vec![]);
    for e in v.args_of("List")? {
        if seen.contains(e) || !e.variables().iter().all(|v| v.is_sym("I")) {
            continue;
        }
        seen.push(e.clone());
        let shift: Mat = m.iter().enumerate().map(|(r, row)| row.iter().enumerate().map(|(c, x)| if r == c { neat(&sub(x, e)) } else { x.clone() }).collect()).collect();
        for w in discrete::null_space(&shift) {
            cols.push(w.iter().map(neat).collect::<Vec<_>>());
            d.push(e.clone());
        }
    }
    Some((discrete::transpose(&cols), d)).filter(|_| cols.len() <= m.len() && !cols.is_empty())
}
fn diagonal(d: &[Expr]) -> Mat {
    (0..d.len()).map(|r| (0..d.len()).map(|c| if r == c { d[r].clone() } else { i(0) }).collect()).collect()
}
/// e^(t A), in the simplest form that exact arithmetic finds
pub fn exponential(m: &Mat, t: &Expr, brain: &mut dyn Brain) -> Option<Mat> {
    let n = m.len();
    let exp = |e: &Expr| Expr::call("Power", vec![s("E"), e.clone()]);
    let clean = |m: Mat| -> Mat { m.iter().map(|r| r.iter().map(neat).collect()).collect() };
    if (0..n).all(|r| (0..n).all(|c| r == c || m[r][c].is_int(0))) {
        return Some(clean(diagonal(&(0..n).map(|k| exp(&mul(&m[k][k], t))).collect::<Vec<_>>())));
    }
    if n == 2 {
        // A - h has the square q, with h half the trace
        let h = neat(&div(&add(&m[0][0], &m[1][1]), &i(2)));
        let q = neat(&sub(&mul(&h, &h), &discrete::det(m)?));
        let sign = numeric::sign_real(&q)?;
        let w = neat(&sqrt(&if sign < 0 { neg(&q) } else { q.clone() }));
        let wt = mul(&w, t);
        let (c, k) = match sign {
            0 => (i(1), t.clone()),
            -1 => (call("Cos", &[&wt]), div(&call("Sin", &[&wt]), &w)),
            _ => (div(&add(&exp(&wt), &exp(&neg(&wt))), &i(2)), div(&sub(&exp(&wt), &exp(&neg(&wt))), &mul(&i(2), &w))),
        };
        let g = exp(&mul(&h, t));
        let cell = |r: usize, j: usize| {
            let x = add(&if r == j { c.clone() } else { i(0) }, &mul(&k, &if r == j { sub(&m[r][j], &h) } else { m[r][j].clone() }));
            if sign > 0 { quod_engine::simplify::expand(&mul(&g, &x)) } else { mul(&g, &x) }
        };
        return Some(clean((0..2).map(|r| (0..2).map(|j| cell(r, j)).collect()).collect()));
    }
    let (p, d) = eigen(m, brain).filter(|e| e.1.len() == n && e.1.iter().all(|v| numeric::real(v).is_some()))?;
    let v = discrete::inverse(&p)?;
    Some(clean(by(&by(&p, &diagonal(&d.iter().map(|l| exp(&mul(l, t))).collect::<Vec<_>>()))?, &v)?.iter().map(|r| r.iter().map(quod_engine::simplify::expand).collect()).collect()))
}
fn decompose(t: &str, brain: &mut dyn Brain) -> Reply {
    let square = |m: &Mat| m.len() == m[0].len();
    if let Some((m, n)) = t.rsplit_once('^').and_then(|(m, n)| Some((m.trim().trim_start_matches("the matrix ").trim_start_matches("what is "), n.trim().trim_matches(['(', ')', '?']).parse::<i64>().ok()?))) {
        if m.ends_with([']', '}', ')']) && m.starts_with(['[', '{', '(']) {
            // (2/3)^2 out of TeX has braces as well, but it is one number
            let m = matrix(m).filter(|m| m.len() > 1)?;
            if !square(&m) {
                return Some(Err("Only square matrices have powers".into()));
            }
            if n.abs() > 200 {
                return Some(Err("The power is too high to write the result out".into()));
            }
            if n == -1 {
                return matrices(&format!("inverse of {}", show(&m)), brain).map(|r| r.map(|f| f.as_usual("The power -1 of a matrix is its inverse")));
            }
            let base = if n < 0 { match discrete::inverse(&m) { Some(v) => v.iter().map(|r| r.iter().map(neat).collect()).collect(), None => return Some(Err("This matrix has no inverse, because its determinant is zero, so it has no negative powers".into())) } } else { m.clone() };
            let mut r = diagonal(&vec![i(1); m.len()]);
            let mut last = r.clone();
            for _ in 0..n.unsigned_abs() {
                last = r;
                r = by(&last, &base)?;
            }
            let (g, why) = graded(if n == 0 || !numbers(&m) { None } else { check::product(&last, &base, &r) }, "The checker repeated the last multiplication and got the same");
            let g = if n.abs() == 2 { g } else { Grade::EXACT };
            let why = if n.abs() == 2 { why } else { "Rows times columns, again and again, in exact arithmetic" };
            return Some(Ok(result(format!("{}^{n}", show(&m)), "Matrix power", &show(&r), g, why).as_usual("The power means repeated matrix products, not powers of the entries").code(format!("MatrixPower[{}, {n}]", show(&m)))));
        }
    }
    if let Some(r) = try_fit(t, &["diagonalise|diagonalize (the) (matrix) *", "(find) (the) diagonalisation|diagonalization of (the) (matrix) *", "(is) (the) (matrix) * diagonalisable|diagonalizable", "(find) (the) eigendecomposition|eigenvalue-decomposition of (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        if !square(&m) {
            return Some(Err("Only square matrices can be diagonalized".into()));
        }
        if !numbers(&m) {
            return None;
        }
        let (p, d) = eigen(&m, brain)?;
        let read = format!("diagonalization of {}", show(&m));
        if d.len() < m.len() {
            // Fewer vectors than needed is a proof only when every eigenvalue is known
            let list = brain.answer(&call("Eigenvalues", &[&show(&m)])).ok()?.result?.args_of("List")?.len();
            return (list == m.len()).then(|| Ok(Found::new(AREA, read).answer("Diagonalization", vec!["not possible".into()], Grade::EXACT, format!("There are only {} independent eigenvectors, and {} are needed", d.len(), m.len()))));
        }
        let v: Mat = discrete::inverse(&p)?.iter().map(|r| r.iter().map(neat).collect()).collect();
        if !same(&by(&m, &p)?, &by(&p, &diagonal(&d))?) {
            return None;
        }
        let mut f = Found::new(AREA, read).answer("Diagonalization", vec![format!("P = {}", show(&p)).into(), format!("D = {}", show(&diagonal(&d))).into()], Grade::EXACT, "A P and P D were worked out exactly and are the same");
        f = f.steps(vec![Step::new("The eigenvalues go on the diagonal of D", d.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", ")), Step::new("Their eigenvectors are the columns of P", &show(&p)), Step::new("Then A = P D P^(-1), with", format!("P^(-1) = {}", show(&v)))]);
        Some(Ok(f.note("The order of the eigenvalues and the length of each vector can be chosen, so other books may show other matrices P.").ask_next([format!("eigenvectors of {}", show(&m))])))
    }) {
        return Some(r);
    }
    // exp([[0,1],[0,0]]) and e^(t [[0,1],[0,0]]) mean the same as the words
    let bare = t.strip_prefix("exp(").or(t.strip_prefix("e^(")).and_then(|r| r.strip_suffix(')')).or(t.strip_prefix("e^")).filter(|r| r.contains("[["));
    let words = bare.map(|r| match r.trim().strip_prefix('t').or(r.trim().strip_suffix('t')) {
        Some(m) => format!("matrix exponential of t times {}", m.trim().trim_matches('*').trim()),
        None => format!("matrix exponential of {r}"),
    });
    let t = words.as_deref().unwrap_or(t);
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) matrix exponential of (the) (matrix) * times t", "(what|find) (is) (the) matrix exponential of (t) (times) (the) (matrix) *", "(what) (is) exp|e^(t (of) *", "(what) (is) exponential of (the) matrix *"], |c| {
        let with_t = has_word(t, &["t", "times t"]);
        let m = matrix(c[0].trim_end_matches(" times t").trim_end_matches(" t"))?;
        if !square(&m) {
            return Some(Err("Only square matrices have an exponential".into()));
        }
        let x = if with_t { s("t") } else { i(1) };
        let r = exponential(&m, &x, brain)?;
        // The derivative of e^(tA) is A e^(tA), and at t = 0 it is the identity
        let v = s("t");
        let general = if with_t { r.clone() } else { exponential(&m, &v, brain)? };
        let d: Mat = general.iter().map(|r| r.iter().map(|e| quod_engine::diff::d(e, &v)).collect()).collect();
        let fine = same(&d, &by(&m, &general)?) && same(&general.iter().map(|r| r.iter().map(|e| neat(&quod_engine::arith::subst(e, &v, &i(0)))).collect()).collect(), &diagonal(&vec![i(1); m.len()]));
        fine.then_some(())?;
        Some(Ok(result(format!("the exponential of {}{}", show(&m), if with_t { " times t" } else { "" }), "Matrix exponential", &show(&r), Grade::EXACT, "Its derivative is A times itself and it starts at the identity matrix, both checked exactly").as_usual("The exponential of the matrix as a whole, not of its entries")))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate|compute) (is) (the) lu (decomposition|factorization|factorisation) of (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        if !numbers(&m) || !square(&m) || m.len() > 6 {
            return None;
        }
        // Rows change places only where a zero is in the way
        let n = m.len();
        let (mut u, mut l, mut order) = (m.clone(), diagonal(&vec![i(1); n]), (0..n).collect::<Vec<_>>());
        for k in 0..n {
            let Some(p) = (k..n).find(|r| !u[*r][k].is_int(0)) else { continue };
            if p != k {
                u.swap(p, k);
                order.swap(p, k);
                for j in 0..k {
                    let x = l[p][j].clone();
                    l[p][j] = std::mem::replace(&mut l[k][j], x);
                }
            }
            for r in k + 1..n {
                l[r][k] = neat(&div(&u[r][k], &u[k][k]));
                u[r] = (0..n).map(|j| neat(&sub(&u[r][j], &mul(&l[r][k], &u[k][j])))).collect();
            }
        }
        let moved: Mat = order.iter().map(|r| m[*r].clone()).collect();
        same(&by(&l, &u)?, &moved).then_some(())?;
        let swaps = order.iter().enumerate().any(|(a, b)| a != *b);
        let mut lines = vec![format!("L = {}", show(&l)).into(), format!("U = {}", show(&u)).into()];
        if swaps {
            lines.push(format!("P = {}", show(&order.iter().map(|r| (0..n).map(|j| i((j == *r) as i64)).collect()).collect())).into());
        }
        let f = Found::new(AREA, format!("LU decomposition of {}", show(&m))).answer("LU decomposition", lines, Grade::EXACT, if swaps { "L times U was multiplied out exactly and gives the matrix with its rows in the order of P" } else { "L times U was multiplied out exactly and gives the matrix" });
        let f = f.steps(vec![Step::words("Subtract multiples of each row from the rows below until only zeros are left under the diagonal: that is U"), Step::words("The multiples, with ones on the diagonal, make up L")]);
        Some(Ok(if swaps { f.note("A zero was in the way, so rows had to change places: P A = L U.") } else { f }.as_usual("L has ones on its diagonal")))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["is (the) (matrix) * (a) positive|negative (semi) definite|semidefinite|semi-definite|positive-definite (matrix)", "is (the) (matrix) * indefinite", "definiteness of (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        if m.len() > 6 || !square(&m) || m.iter().flatten().any(|e| e.as_rat().is_none()) {
            return None;
        }
        if !same(&m, &discrete::transpose(&m)) {
            return Some(Err("Definite is said of symmetric matrices, and this one is not symmetric".into()));
        }
        let n = m.len();
        // The determinants of every choice of rows with the same columns decide it, zeros included
        let minor = |set: usize| {
            let k: Vec<usize> = (0..n).filter(|j| set >> j & 1 == 1).collect();
            discrete::det(&k.iter().map(|r| k.iter().map(|c| m[*r][*c].clone()).collect()).collect()).map(|d| neat(&d))
        };
        let all: Vec<(u32, Expr)> = (1..1usize << n).map(|s| Some((s.count_ones(), minor(s)?))).collect::<Option<_>>()?;
        let leading: Vec<Expr> = (1..=n).map(|k| minor((1 << k) - 1)).collect::<Option<_>>()?;
        let odd = |k: u32| k % 2 == 1;
        let kind = if leading.iter().all(is_positive) {
            "positive definite"
        } else if leading.iter().enumerate().all(|(k, d)| if k % 2 == 0 { is_negative(d) } else { is_positive(d) }) {
            "negative definite"
        } else if all.iter().all(|(_, d)| !is_negative(d)) {
            if all.iter().all(|(_, d)| d.is_int(0)) { "zero" } else { "positive semidefinite" }
        } else if all.iter().all(|(k, d)| if odd(*k) { !is_positive(d) } else { !is_negative(d) }) {
            "negative semidefinite"
        } else {
            "indefinite"
        };
        let lo = t.to_lowercase();
        let asked = if has_word(&lo, &["indefinite"]) { "indefinite".to_string() } else { format!("{} {}", if has_word(&lo, &["negative"]) { "negative" } else { "positive" }, if lo.contains("semi") { "semidefinite" } else { "definite" }) };
        // The zero matrix is semidefinite both ways, and a definite one is semidefinite too
        let yes = kind == asked || asked.ends_with("semidefinite") && (kind == "zero" || kind == asked.replace("semi", ""));
        let line = if lo.starts_with("definiteness") { kind.to_string() } else if yes { format!("Yes, it is {asked}") } else { format!("No, it is {}", if kind == "zero" { "the zero matrix" } else { kind }) };
        Some(Ok(Found::new(AREA, format!("definiteness of {}", show(&m))).answer("Definiteness", vec![line.into()], Grade::EXACT, "The signs of the determinants inside the matrix decide it, and all were calculated exactly").steps(vec![Step::new("Determinants from the upper left corner, growing by one row and column", leading.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(", ")), Step::words("All positive: positive definite. Signs -, +, -, ...: negative definite. Otherwise the other determinants on the diagonal decide")])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate|compute) (is) (the) cholesky (decomposition|factorization|factorisation) of (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        if !numbers(&m) || m.len() > 6 {
            return None;
        }
        if !square(&m) || !same(&m, &discrete::transpose(&m)) {
            return Some(Err("Only a symmetric matrix has this decomposition".into()));
        }
        let n = m.len();
        let mut l: Mat = vec![vec![i(0); n]; n];
        for r in 0..n {
            for k in 0..=r {
                let rest = neat(&sub(&m[r][k], &Expr::call("Plus", (0..k).map(|j| mul(&l[r][j], &l[k][j])).collect())));
                if r == k {
                    if !is_positive(&rest) {
                        return Some(Err("This matrix is not positive definite, so it has no Cholesky decomposition".into()));
                    }
                    l[r][r] = neat(&sqrt(&rest));
                } else {
                    l[r][k] = neat(&div(&rest, &l[k][k]));
                }
            }
        }
        same(&by(&l, &discrete::transpose(&l))?, &m).then_some(())?;
        Some(Ok(Found::new(AREA, format!("Cholesky decomposition of {}", show(&m))).answer("Cholesky decomposition", vec![format!("L = {}", show(&l)).into()], Grade::EXACT, "L times its transpose was multiplied out exactly and gives the matrix").value(&show(&l)).steps(vec![Step::new("Find L row by row from", "A = L L^T"), Step::words("Every number on the diagonal is the root of what is left there; every other is what is left, divided by the diagonal above it")])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) qr (decomposition|factorization|factorisation) of (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        if !numbers(&m) || m[0].len() > m.len() || m.len() > 5 {
            return None;
        }
        let a = discrete::transpose(&m);
        let dot = |a: &[Expr], b: &[Expr]| neat(&Expr::call("Plus", a.iter().zip(b).map(|(x, y)| mul(x, y)).collect()));
        let mut qs: Vec<Vec<Expr>> = vec![];
        let mut r: Mat = vec![vec![i(0); a.len()]; a.len()];
        for (j, col) in a.iter().enumerate() {
            let mut v = col.clone();
            for (k, q) in qs.iter().enumerate() {
                r[k][j] = dot(q, col);
                v = v.iter().zip(q).map(|(x, y)| neat(&sub(x, &mul(&r[k][j], y)))).collect();
            }
            r[j][j] = neat(&sqrt(&dot(&v, &v)));
            if r[j][j].is_int(0) {
                return Some(Err("The columns depend on each other, so this decomposition is not unique. Quod only gives it for independent columns".into()));
            }
            qs.push(v.iter().map(|x| neat(&div(x, &r[j][j]))).collect());
        }
        let q = discrete::transpose(&qs);
        same(&by(&q, &r)?, &m).then_some(())?;
        Some(Ok(Found::new(AREA, format!("QR decomposition of {}", show(&m))).answer("QR decomposition", vec![format!("Q = {}", show(&q)).into(), format!("R = {}", show(&r)).into()], Grade::EXACT, "Q times R was multiplied out exactly and gives the matrix").steps(vec![Step::words("Take the columns one after the other, remove the parts along the columns before (the method of Gram and Schmidt), and divide by the length"), Step::words("The lengths and the removed parts make up R")]).note("Software often chooses other signs: a column of Q and the row of R that belongs to it can both change their sign.")))
    }) {
        return Some(r);
    }
    try_fit(t, &["(what|find) (are|is) (the) singular values of (the) (matrix) *", "(what|find) (is) (the) condition number of (the) (matrix) *"], |c| {
        let m = matrix(c[0])?;
        if !numbers(&m) {
            return None;
        }
        let tall = m.len() >= m[0].len();
        let g = if tall { by(&discrete::transpose(&m), &m)? } else { by(&m, &discrete::transpose(&m))? };
        let v = brain.answer(&call("Eigenvalues", &[&show(&g)])).ok()?.result?;
        let mut l: Vec<Expr> = v.args_of("List").filter(|l| l.len() == g.len())?.iter().map(|e| quod_engine::simplify::radsimp(&neat(&sqrt(e)))).map(|e| neat(&e)).collect();
        l.iter().all(|e| numeric::real(e).is_some()).then_some(())?;
        l.sort_by(|a, b| numeric::real(b).unwrap().total_cmp(&numeric::real(a).unwrap()));
        let given = Step::new("The matrix times its transpose", &show(&g));
        let list = l.iter().map(|e| if e.args().is_empty() { e.to_string() } else { format!("{e} ≈ {}", short(e, 8)) });
        if has_word(t, &["singular"]) {
            return Some(Ok(Found::new(AREA, format!("singular values of {}", show(&m))).answer("Singular values", list.map(Piece::from).collect(), Grade::EXACT, "The square roots of the eigenvalues of the matrix times its transpose, exactly").steps(vec![given, Step::new("Its eigenvalues", &v)])));
        }
        if !square(&m) || l.last()?.is_int(0) {
            return Some(Err("This matrix has no inverse, so its condition number is infinite".into()));
        }
        let k = div(&l[0], l.last()?);
        let mut f = Found::new(AREA, format!("condition number of {}", show(&m))).answer("Condition number", vec![format!("≈ {}", short(&k, 8)).into()], Grade::ENCLOSED, "The largest singular value divided by the smallest; the digits are guaranteed");
        f.answer.as_mut()?.value = Some(k);
        Some(Ok(f.as_usual("For the usual length of vectors (the 2-norm)").steps(vec![given, Step::new("Singular values", list.collect::<Vec<_>>().join(", "))])))
    })
}
fn operate(how: &str, m: &Mat, n: &Mat) -> Option<Result<Found, String>> {
    let entry = |plus: bool| -> Mat { m.iter().zip(n).map(|(r, q)| r.iter().zip(q).map(|(a, b)| neat(&if plus { add(a, b) } else { sub(a, b) })).collect()).collect() };
    let (plus, minus) = (has_word(how, &["plus", "add"]) || how.contains('+'), has_word(how, &["minus"]) || how.contains(" - "));
    if plus || minus {
        if m.len() != n.len() || m[0].len() != n[0].len() {
            return Some(Err("Only matrices of the same size can be added or subtracted".into()));
        }
        return Some(Ok(result(format!("{} {} {}", show(m), if plus { "+" } else { "-" }, show(n)), if plus { "Matrix sum" } else { "Matrix difference" }, &show(&entry(plus)), Grade::EXACT, "Entry by entry, in exact arithmetic")));
    }
    if m[0].len() != n.len() {
        return Some(Err(format!("These matrices cannot be multiplied: the first has {} columns and the second {} rows", m[0].len(), n.len())));
    }
    let v: Mat = discrete::dot(m, n)?.iter().map(|r| r.iter().map(neat).collect()).collect();
    let (g, why) = graded(check::product(m, n, &v), "The checker multiplied the matrices again and got the same");
    let mut steps = vec![];
    if v.len() * v[0].len() <= 9 {
        for (r, row) in v.iter().enumerate() {
            for (c, e) in row.iter().enumerate() {
                steps.push(Step::new(format!("Row {} times column {}", r + 1, c + 1), format!("{} = {e}", (0..n.len()).map(|k| format!("({})*({})", m[r][k], n[k][c])).collect::<Vec<_>>().join(" + "))));
            }
        }
    }
    Some(Ok(result(format!("matrix product of {} and {}", show(m), show(n)), "Matrix product", &show(&v), g, why).as_usual("Read as the matrix product, rows times columns, not entry by entry").steps(steps).code(format!("{} . {}", show(m), show(n)))))
}
fn vectors(t: &str) -> Option<Result<Found, String>> {
    let dot = |a: &[Expr], b: &[Expr]| neat(&Expr::call("Plus", a.iter().zip(b).map(|(x, y)| mul(x, y)).collect()));
    let size = |a: &[Expr]| neat(&sqrt(&dot(a, a)));
    let two = |c: &[&str]| -> Option<Result<(Vec<Expr>, Vec<Expr>), String>> {
        let (mut a, mut b) = (vector(c[0])?, vector(c[1])?);
        // 3i + 4j has no third part unless the other one does
        if a.len() == 3 && b.len() == 2 && a[2].is_int(0) && !c[0].contains(',') {
            a.pop();
        } else if b.len() == 3 && a.len() == 2 && b[2].is_int(0) && !c[1].contains(',') {
            b.pop();
        }
        Some(if a.len() == b.len() { Ok((a, b)) } else { Err("The two vectors have different numbers of parts".into()) })
    };
    let sum = |a: &[Expr], b: &[Expr], d: &Expr| Step::new("Multiply the parts in pairs and add", format!("{} = {d}", a.iter().zip(b).map(|(x, y)| format!("({x})*({y})")).collect::<Vec<_>>().join(" + ")));
    if let Some(r) = try_fit(t, &["(what|find|calculate) (is) (the) dot|scalar|inner product of|between (the) (vectors) * and|with *", "(what|find|calculate) (is) * dot *"], |c| {
        Some(two(c)?.map(|(a, b)| {
            let d = dot(&a, &b);
            let p = result(format!("dot product of {} and {}", point(&a), point(&b)), "Dot product", &d, Grade::EXACT, "Multiply the parts in pairs and add, exactly").steps(vec![sum(&a, &b, &d)]);
            if d.is_int(0) { p.note("The dot product is zero, so the vectors are perpendicular.") } else { p }
        }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate) (is) (the) cross|vector product of|between (the) (vectors) * and|with *", "(what|find|calculate) (is) * cross *", "(what|find|calculate) (is) (the) (vector) (cross) product (of) * x|×|and *"], |c| {
        let (a, b) = match two(c)? {
            Ok(v) => v,
            Err(m) => return Some(Err(m)),
        };
        if a.len() != 3 {
            return Some(Err("The cross product needs vectors with three parts".into()));
        }
        let p = |j: usize, k: usize| neat(&sub(&mul(&a[j], &b[k]), &mul(&a[k], &b[j])));
        let v = vec![p(1, 2), p(2, 0), p(0, 1)];
        let steps = [(1, 2, "First"), (2, 0, "Second"), (0, 1, "Third")].iter().zip(&v).map(|((j, k, w), r)| Step::new(format!("{w} part"), format!("({})*({}) - ({})*({}) = {r}", a[*j], b[*k], a[*k], b[*j]))).collect();
        let len = size(&v);
        let mut f = Found::new(AREA, format!("cross product of {} and {}", point(&a), point(&b))).answer("Cross product", vec![point(&v).into()], Grade::EXACT, "Exact arithmetic with the definition").steps(steps);
        f.answer.as_mut().unwrap().value = Some(Expr::list(v));
        Some(Ok(f.rows("properties", "Also", vec![Row::new("Area of the parallelogram they span", &len, Grade::EXACT)])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate) (is) (the) angle between (the) (vectors) * and *"], |c| {
        let (a, b) = match two(c)? {
            Ok(v) => v,
            Err(m) => return Some(Err(m)),
        };
        let (la, lb) = (size(&a), size(&b));
        if la.is_int(0) || lb.is_int(0) {
            return Some(Err("The zero vector has no direction, so there is no angle".into()));
        }
        let d = dot(&a, &b);
        let k = neat(&div(&d, &mul(&la, &lb)));
        let v = neat(&Expr::call("ArcCos", vec![k.clone()]));
        let p = Found::new(AREA, format!("angle between {} and {}", point(&a), point(&b))).answer("Angle", vec![degrees(&v).into()], Grade::EXACT, "The dot product divided by both lengths is the cosine of the angle").value(&v);
        Some(Ok(p.steps(vec![sum(&a, &b, &d), Step::new("Divide by both lengths", format!("{d}/({la} * {lb}) = {k}")), Step::new("The angle with this cosine, in radians", &v)])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate) (is) (the) projection of (the) (vector) * onto|on (the) (vector) *"], |c| {
        let (a, b) = match two(c)? {
            Ok(v) => v,
            Err(m) => return Some(Err(m)),
        };
        let bb = dot(&b, &b);
        if bb.is_int(0) {
            return Some(Err("Nothing can be projected onto the zero vector".into()));
        }
        let k = neat(&div(&dot(&a, &b), &bb));
        let v: Vec<Expr> = b.iter().map(|x| neat(&mul(&k, x))).collect();
        let mut f = Found::new(AREA, format!("projection of {} onto {}", point(&a), point(&b))).answer("Projection", vec![point(&v).into()], Grade::EXACT, "The part of the first vector that points along the second, exactly").steps(vec![Step::new("Dot product over the square of the second length", format!("{}/{bb} = {k}", dot(&a, &b))), Step::new("Times the second vector", point(&v))]);
        f.answer.as_mut().unwrap().value = Some(Expr::list(v));
        Some(Ok(f))
    }) {
        return Some(r);
    }
    try_fit(t, &["(what|find|calculate) (is) (the) magnitude|length|norm|size of (the) (vector) *", "(what|find|calculate) (is) (the) (a) unit vector (in) (the) (direction) of|along (the) (vector) *", "normalise|normalize (the) (vector) *"], |c| {
        let v = vector(c[0])?;
        let l = size(&v);
        if v.iter().all(|e| numeric::real(e) == Some(0.0)) && !has_word(t, &["magnitude", "length", "norm", "size"]) {
            return Some(Err("The zero vector has no direction".into()));
        }
        let root = Step::new("Add the squares and take the root", format!("sqrt({}) = {l}", v.iter().map(|x| format!("({x})^2")).collect::<Vec<_>>().join(" + ")));
        if has_word(t, &["magnitude", "length", "norm", "size"]) {
            return Some(Ok(Found::exact(AREA, format!("length of the vector {}", point(&v)), "Length", &l, "The theorem of Pythagoras applied to the parts").steps(vec![root])));
        }
        let u: Vec<Expr> = v.iter().map(|x| neat(&div(x, &l))).collect();
        let mut f = Found::new(AREA, format!("unit vector along {}", point(&v))).answer("Unit vector", vec![point(&u).into()], Grade::EXACT, "The vector divided by its length").steps(vec![root, Step::new("Divide every part by the length", point(&u))]);
        f.answer.as_mut().unwrap().value = Some(Expr::list(u));
        Some(Ok(f))
    })
}
/// Linear systems by elimination, substitution or Cramer's rule, when the method is named
fn systems(t: &str) -> Option<Result<Found, String>> {
    try_fit(t, &["solve (the) (system) (of) (equations) * by|using|with (gaussian|gauss) elimination", "solve (the) (system) (of) (equations) * by|using|with cramer's rule", "(use) gaussian elimination (to) (solve) (on|for) *"], |c| {
        let e = math(c[0]).or_else(|| parts(c[0]).iter().map(|p| math(p)).collect::<Option<Vec<_>>>().map(Expr::list))?;
        let eqs = e.args_of("List").or(e.args_of("And"))?.to_vec();
        let vars = e.variables();
        let row = |q: &Expr| -> Option<Vec<Expr>> {
            let [l, r] = q.args_of("Equal")? else { return None };
            let mut rest = undecimal(&sub(l, r));
            let mut out = vec![];
            for v in &vars {
                let (a, b) = quod_engine::simplify::linear(&rest, v)?;
                if !a.variables().is_empty() {
                    return None;
                }
                out.push(neat(&a));
                rest = b;
            }
            if !rest.variables().is_empty() {
                return None;
            }
            out.push(neat(&neg(&rest)));
            Some(out)
        };
        let m: Mat = eqs.iter().map(row).collect::<Option<_>>()?;
        let n = vars.len();
        if n > 6 {
            return None;
        }
        let read = format!("the system {}", eqs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", "));
        if has_word(t, &["cramer"]) {
            if m.len() != n {
                return Some(Err("Cramer's rule needs as many equations as unknowns".into()));
            }
            let a: Mat = m.iter().map(|r| r[..n].to_vec()).collect();
            let d = neat(&discrete::det(&a)?);
            if d.is_int(0) {
                return Some(Err("The determinant is zero, so Cramer's rule does not apply: there is no single solution".into()));
            }
            let mut steps = vec![Step::new("Determinant of the factors", format!("D = {d}"))];
            let mut v = vec![];
            for k in 0..n {
                let b: Mat = m.iter().map(|r| (0..n).map(|j| if j == k { r[n].clone() } else { r[j].clone() }).collect()).collect();
                let dk = neat(&discrete::det(&b)?);
                let x = neat(&div(&dk, &d));
                steps.push(Step::new(format!("Put the right sides into column {}", k + 1), format!("{} = {dk}/{d} = {x}", vars[k])));
                v.push(x);
            }
            return Some(Ok(solution(read, &vars, &m, &v, steps)));
        }
        let (r, at, mut steps) = eliminate(&m, n);
        steps.insert(0, Step::new("Write the factors and the right sides as a matrix", &show(&m)));
        if r.iter().any(|row| row[..n].iter().all(|e| e.is_int(0)) && !row[n].is_int(0)) {
            return Some(Ok(Found::new(AREA, read).answer("Solutions", vec!["no solution: the equations contradict each other".into()], Grade::EXACT, "Elimination leads to a row that says 0 = 1").steps(steps)));
        }
        if at.len() < n {
            let free: Vec<String> = (0..n).filter(|k| !at.contains(k)).map(|k| vars[k].to_string()).collect();
            return Some(Ok(Found::new(AREA, read).answer("Solutions", vec![format!("infinitely many: {} can be any number", free.join(", ")).into()], Grade::EXACT, "Elimination leaves fewer equations than unknowns").steps(steps)));
        }
        let v: Vec<Expr> = (0..n).map(|k| r[k][n].clone()).collect();
        Some(Ok(solution(read, &vars, &m, &v, steps)))
    })
}
fn solution(read: String, vars: &[Expr], m: &Mat, v: &[Expr], steps: Vec<Step>) -> Found {
    let n = vars.len();
    let a: Mat = m.iter().map(|r| r[..n].to_vec()).collect();
    let b: Vec<Expr> = m.iter().map(|r| r[n].clone()).collect();
    let (g, why) = graded(check::linear_solution(&a, v, &b), "The checker put the solution into every equation");
    let mut f = Found::new(AREA, read).answer("Solutions", vec![vars.iter().zip(v).map(|(x, v)| format!("{x} = {v}")).collect::<Vec<_>>().join(", ").into()], g, why).steps(steps);
    f.answer.as_mut().unwrap().value = Some(Expr::list(vec![Expr::list(vars.iter().zip(v).map(|(x, v)| call("Rule", &[x, v])).collect())]));
    f
}
/// {{1,2},{3,4}} x = {5,6}, written out as equations
fn matrix_equation(t: &str) -> Reply {
    let c = fits(t, "(solve) * x = *").into_iter().next()?;
    let (m, b) = (matrix(c[0])?, vector(c[1]).or_else(|| Some(matrix(c[1])?.into_iter().flatten().collect()))?);
    if m.len() != b.len() {
        return Some(Err(format!("The matrix has {} rows and the right side {} entries, so they do not fit together", m.len(), b.len())));
    }
    let eqs: Vec<String> = m.iter().zip(&b).map(|(r, b)| format!("{} = {b}", r.iter().enumerate().map(|(k, a)| format!("({a})*x{}", k + 1)).collect::<Vec<_>>().join(" + "))).collect();
    systems(&format!("solve {} by elimination", eqs.join(", ")))
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    if let Some(r) = matrix_equation(t) {
        return Some(r);
    }
    if let Some(r) = systems(t) {
        return Some(r);
    }
    if !t.contains(['(', '[', '{', '<', '⟨']) && !t.contains(" i") && !t.contains('j') {
        return None;
    }
    decompose(t, brain).or_else(|| vectors(t)).or_else(|| matrices(t, brain))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t, &mut quod_engine::Engine::new()) {
            Some(Ok(f)) => f.answer.unwrap().lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" | "),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn taken_apart() {
        for (q, a) in [
            ("lu decomposition of [[2,1],[4,5]]", "L = {{1, 0}, {2, 1}} | U = {{2, 1}, {0, 3}}"),
            ("lu decomposition of [[0,1],[1,0]]", "L = {{1, 0}, {0, 1}} | U = {{1, 0}, {0, 1}} | P = {{0, 1}, {1, 0}}"),
            ("cholesky decomposition of [[4,2],[2,2]]", "L = {{2, 0}, {1, 1}}"),
            ("cholesky decomposition of [[1,2],[2,1]]", "! This matrix is not positive definite, so it has no Cholesky decomposition"),
            ("qr decomposition of [[3,0],[4,5]]", "Q = {{3/5, -4/5}, {4/5, 3/5}} | R = {{5, 4}, {0, 3}}"),
            ("diagonalize [[1,1],[0,1]]", "not possible"),
            ("exp([[0,1],[0,0]])", "{{1, 1}, {0, 1}}"),
            ("e^(t [[1,0],[0,2]])", "{{E^t, 0}, {0, E^(2*t)}}"),
            ("[[0,1],[0,0]]^2", "{{0, 0}, {0, 0}}"),
            ("[[1,2,3],[4,5,6]]^2", "! Only square matrices have powers"),
            ("for which k is the matrix [[1,k],[k,4]] singular", "k = -2 | k = 2"),
            ("for which k is the matrix [[1,k],[k,4]] invertible", "k != -2 and k != 2"),
            ("for which k is the matrix [[1,k],[2,2k]] invertible", "no k"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
    #[test]
    fn by_hand() {
        for (q, a) in [
            ("det [[1,2],[3,4]]", "-2"),
            ("determinant of {{2,0,1},{1,3,2},{1,1,1}}", "0"),
            ("inverse of [[1,2],[3,4]]", "{{-2, 1}, {3/2, -1/2}}"),
            ("[[1,2],[3,4]] * [[5,6],[7,8]]", "{{19, 22}, {43, 50}}"),
            ("[[1,2],[3,4]]+[[5,6],[7,8]]", "{{6, 8}, {10, 12}}"),
            ("rank of {{1,2},{2,4}}", "1"),
            ("rref [[1,2,3],[4,5,6]]", "{{1, 0, -1}, {0, 1, 2}}"),
            ("dot product of (1,2,3) and (4,5,6)", "32"),
            ("cross product of (1,2,3) and (4,5,6)", "(-3, 6, -3)"),
            ("angle between (1,0) and (1,1)", "45°"),
            ("magnitude of the vector (3,4)", "5"),
            ("magnitude of 3i + 4j", "5"),
            ("solve x+y=3, x-y=1 by elimination", "x = 2, y = 1"),
            ("inverse of [[1,2],[2,4]]", "! This matrix has no inverse, because its determinant is zero"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
