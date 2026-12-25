//! The kernel as a help for the plotter. Data is worked out here, exactly first and turned into numbers last, so that a page,
//! a notebook and a file show the same picture. A formula that the plotter does not know is put in words that it does: then it
//! still has bounds. What is left is a function point by point, and the picture says that it was sampled.
use quod_bridge::reply::limits;
use quod_expr::Expr;
use quod_graphics::{Help, Points, Request};
use quod_kernel::Kernel;
use quod_num::work::{after, Limits};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// What all points of a function that has to be asked for one by one may take, in seconds.
const POINTS: f64 = 4.0;

struct Hand {
    kernel: Mutex<Kernel>,
    late: Arc<AtomicBool>,
}
impl Hand {
    fn run(&self, e: &Expr, lim: Limits, depth: Option<usize>) -> Result<Expr, String> {
        let mut k = self.kernel.lock().map_err(|_| "The evaluator broke off")?.fork();
        k.depth = depth.unwrap_or(k.depth);
        k.answer(e, lim).value().cloned().map_err(|r| r.text.clone())
    }
}
/// Names that nobody has given a value.
fn fresh(vars: &[Expr]) -> Vec<Expr> {
    (0..vars.len()).map(|k| Expr::sym(&format!("\u{1}{k}"))).collect()
}
fn put(e: &Expr, from: &[Expr], to: &[Expr]) -> Expr {
    e.rebuild_with(&|t| from.iter().position(|v| v == t).map(|k| to[k].clone()), &mut |t| t)
}
fn number(e: &Expr) -> Option<f64> {
    e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64()))
}
impl Help for Hand {
    fn value(&self, e: &Expr) -> Result<Expr, String> {
        let v = self.run(e, limits(), None)?;
        // 10^20 Pi - Floor[10^20 Pi] has no digit left in machine numbers
        let open = v.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "List" | "Rule" | "Labeled" | "Style" | "Missing" | "Association" | "Quantity")));
        let n = |v: &Expr| self.run(&Expr::call("N", vec![v.clone(), Expr::from(20)]), limits(), None).ok();
        Ok(if open { n(&v).unwrap_or(v) } else { v })
    }
    fn formula(&self, e: &Expr, vars: &[Expr]) -> Option<Expr> {
        let own = fresh(vars);
        let v = self.run(&put(e, vars, &own), Limits { units: Some(300_000_000), late: after(3.0), ..limits() }, Some(quod_bridge::beside::LOOK)).ok()?;
        Some(put(&v, &own, vars)).filter(|v| v != e)
    }
    fn points(&self, e: &Expr, vars: &[Expr]) -> Option<Points> {
        if let Some(f) = quod_bridge::numeric::points(e, vars) {
            return Some(f);
        }
        let (k, own, late) = (Mutex::new(self.kernel.lock().ok()?.fork()), fresh(vars), self.late.clone());
        let (e, end) = (put(e, vars, &own), after(POINTS));
        let f = move |x: &[f64]| {
            if end.as_ref().is_some_and(|f| f()) {
                late.store(true, Ordering::Relaxed);
                return f64::NAN;
            }
            let at: Vec<Expr> = x.iter().map(|x| Expr::real(*x)).collect();
            let one = Limits { units: Some(30_000_000), ..limits() };
            // The study of a curve also asks far outside of the window. There fib[-10^6] goes down for ever, and must not
            // take the time of the points that are seen
            let mut k = match k.lock() { Ok(k) => k.fork(), Err(_) => return f64::NAN };
            k.depth = quod_bridge::beside::LOOK;
            k.answer(&Expr::call("N", vec![put(&e, &own, &at)]), one).value().ok().and_then(number).unwrap_or(f64::NAN)
        };
        // Something that has no value anywhere is no function
        let known = [0.37, 1.73, 2.0, 5.0, -1.0].iter().any(|t| f(&vec![*t; vars.len()]).is_finite());
        known.then(|| Arc::new(f) as Points)
    }
    fn late(&self) -> bool {
        self.late.load(Ordering::Relaxed)
    }
}
/// What a picture is asked for with: the kernel knows what this session has defined.
pub fn request(k: &Kernel) -> Request {
    Request { help: Some(Arc::new(Hand { kernel: Mutex::new(k.fork()), late: Arc::default() })), ..Request::default() }
}
