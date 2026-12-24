//! What the kernel and the old engine owe each other: the stop button, values of names, conditions as expressions.
use quod_expr::parse;
use quod_kernel::Kernel;
use quod_num::{work::Limits, Busy};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn on_a_big_stack(f: fn()) {
    std::thread::Builder::new().stack_size(256 << 20).spawn(f).unwrap().join().unwrap();
}
fn kernel() -> Kernel {
    Kernel::new(quod_bridge::registry(&[]).unwrap())
}
#[test]
fn the_stop_button_works_inside_the_old_engine() {
    on_a_big_stack(|| {
        let mut k = kernel();
        let mut slow = vec![];
        for q in [
            "FactorInteger[(10^45+9)(10^47+63)(10^51+121)]",
            "Factor[Expand[(x^40+3x^7+1)(x^41-5x^3+7)(x^43+x+1)]]",
            "Integrate[Sin[x^3+1]^5 Exp[x^2]/(x^7+x+1)^3,x]",
            "Integrate[Sqrt[x^5+x+1]/(x^3+Log[x+7]),{x,1,300}]",
            "Det[Table[a^(i j)+b^i-c^j+d i j,{i,9},{j,9}]]",
            "GroebnerBasis[{x^5+y^4+z^3-1,x^3+y^3+z^2-1,x^4+y z^3-x},{x,y,z}]",
            "Solve[{x^5+y^4==3,x^3 y^3+y^2==x+1},{x,y}]",
            "Sum[Sin[k]/k^2,{k,1,10000000}]",
            "PrimePi[10^12]",
            "Expand[(a+b+c+d+f+g)^40]",
            "Simplify[Expand[(Sin[x]+Cos[y]+Tan[z]+x y)^14]]",
            "Series[Exp[Sin[x+x^2]]/(1+x+x^5)^3,{x,0,90}]",
            "Limit[(Sin[x]^3-Tan[x]^3+Exp[x^2]-1)/(x Log[1+x]-ArcTan[x^2]),x->0]",
            "Inverse[Table[1/(a+i b+j^2 c),{i,7},{j,7}]]",
            "Eigenvalues[Table[1/(i+j)+i^j,{i,14},{j,14}]]",
            "LinearSolve[Table[x^(i j)+i,{i,9},{j,9}],Range[9]]",
            "NSolve[x^140+3 x^7+x-1==0,x]",
            "Solve[x^12+a x^5+b x+1==0,x]",
            "DSolve[y''[x]+x^3 y'[x]+Sin[x] y[x]==Exp[x],y[x],x]",
            "NIntegrate[Sin[1000 x^2]/Sqrt[x],{x,0,40}]",
            "Sum[(k^9+3k+1)/(k^12+k^5+7),{k,1,n}]",
            "D[Sin[Cos[Tan[Exp[x^2]+x]]],{x,9}]",
            "Factor[Expand[(x^6+y^5+z^3+1)(x^7-y^4 z+2)(x y z+x^5+3)]]",
            "Reduce[x^9-x^5+x^2>1/3,x]",
            "Table[Integrate[x^k Exp[x]/(x^2+k),x],{k,1,60}]",
            "Plot[Sum[Sin[k x]/k,{k,1,300}],{x,0,7}]",
        ] {
            let stop = Arc::new(AtomicBool::new(false));
            let (press, e, busy) = (stop.clone(), parse(q).unwrap(), Busy::start());
            let own = busy.clone();
            let watch = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(150));
                press.store(true, Ordering::Relaxed);
                own.took()
            });
            let _ = k.answer(&e, Limits { cancel: Some(stop), ..Default::default() });
            let done = busy.took();
            let late = done.saturating_sub(watch.join().unwrap());
            // What counts is that nothing runs to its end.
            if late > Duration::from_secs(1) {
                slow.push(format!("{q} went on for {late:?}"));
            }
        }
        assert!(slow.is_empty(), "{}", slow.join("\n"));
    });
}
/// The clock counts inside the old engine too, whichever of its routines takes the time. Long sums are what a person asks for
/// first, and they may take a moment, but not longer than the clock allows.
#[test]
fn the_clock_reaches_every_routine() {
    on_a_big_stack(|| {
        const CLOCK: Duration = Duration::from_millis(300);
        let mut slow = vec![];
        for q in [
            "Sum[a[i],{i,1,6000}]",
            "Sum[Sqrt[k],{k,1,8000}]",
            "Sum[Sin[k],{k,1,8000}]",
            "Sum[Log[k],{k,1,20000}]",
            "Sum[KroneckerDelta[k,3],{k,1,10000}]",
            "Sum[1/i^2,{i,6000}]",
            "Sum[h[i],{i,8000}]",
            "Sum[1/(k^3+1),{k,1,40000}]",
            "Product[1+1/k^2,{k,1,30000}]",
            "D[Nest[Sin[#]*x&,x,250],x]",
            "D[Nest[Sin[#]*x&,x,40],{x,3}]",
            "Limit[Nest[Sin[#]+x&,x,60],x->0]",
            "Integrate[Nest[Sin[#]+x&,x,40],x]",
            "Integrate[Sum[Sin[k x],{k,1,300}],{x,0,1}]",
            "Solve[Nest[Sin[#]+x&,x,40]==1,x]",
            "Simplify[Nest[Sin[#]+x&,x,300]]",
        ] {
            let start = Busy::start();
            let own = start.clone();
            let _ = kernel().answer(&parse(q).unwrap(), Limits { late: Some(Arc::new(move || own.took() > CLOCK)), ..Default::default() });
            // What counts is that nothing runs to its end.
            if start.took() > CLOCK + Duration::from_secs(1) {
                slow.push(format!("{q} took {:?}", start.took()));
            }
        }
        assert!(slow.is_empty(), "{}", slow.join("\n"));
    });
}
#[test]
fn values_and_conditions_cross_the_bridge() {
    on_a_big_stack(|| {
        // The answer would speak about x, which means 5. Better no answer than one for 5.
        for q in ["x = 5; Integrate[x^2, x]", "x = 5; Solve[x^2 == 4, x]", "x = 5; D[x^2, x]", "x = 5; Series[Sin[x], {x, 0, 3}]",
            "x = 5; TangentLine[x^2, x, 1]", "x = 5; GroebnerBasis[{x + 1}, {x}]", "x = 5; CharacteristicPolynomial[{{1, 2}, {3, 4}}, x]"] {
            assert_eq!(kernel().answer(&parse(q).unwrap(), Limits::default()).value().unwrap_err().text, "5 is not a variable", "{q}");
        }
        // These take them as they were typed, and the answer speaks about the name.
        for q in ["x = 5; FindRoot[Cos[x] == x, {x, 1}]", "x = 5; FunctionDomain[Sqrt[x], x]"] {
            assert!(kernel().answer(&parse(q).unwrap(), Limits::default()).value().unwrap_err().text.starts_with("x has the value 5 already"), "{q}");
        }
        // A formula that does not cover a case says so. It does not say that there is no value: this sum is 3.
        for q in ["Sum[k, {k, a, b}] /. {a -> 1, b -> 5/2}", "Sum[k, {k, 3, n}] /. n -> 1", "Integrate[1/(x^2+a^2), {x, 0, Infinity}] /. a -> -2"] {
            assert!(kernel().answer(&parse(q).unwrap(), Limits::default()).value().unwrap_err().text.starts_with("The formula that was found does not cover this case"), "{q}");
        }
        // All values that it saw are 0 as machine numbers, and the integral is about 3*10^-435.
        assert!(kernel().answer(&parse("NIntegrate[Exp[-1000 - x], {x, 0, 1}]").unwrap(), Limits::default()).value().is_err());
        for (q, value, conditions) in [
            // A function of the user is evaluated by the kernel, also deep inside.
            ("f[t_] := t^3; D[f[x], x]", "3 x^2", vec![]),
            ("f[t_] := t^3; Integrate[f[x], {x, 0, 2}]", "4", vec![]),
            ("f[t_] := Sqrt[t]; FunctionDomain[f[x], x]", "x >= 0", vec![]),
            ("a = 3; Solve[x^2 == a^2, x]", "{{x -> -3}, {x -> 3}}", vec![]),
            // The variable is a name of its own, whatever it is outside.
            ("x = 5; Sum[x^2, {x, 1, 3}]", "14", vec![]),
            ("x = 5; Table[x^2, {x, 3}]; x", "5", vec![]),
            ("x = 5; Integrate[x^2, {x, 0, 1}]", "1/3", vec![]),
            ("x = 5; Limit[x^2, x -> 3]", "9", vec![]),
            ("x = 5; Sum[x, {x, 1, n}]", "n (n + 1)/2", vec!["n >= 0", "Element[n, Integers]"]),
            // Conditions are expressions.
            ("Product[k, {k, 1, n}]", "n!", vec!["n >= 0", "Element[n, Integers]"]),
            ("Sum[k, {k, 1, n}] /. n -> 10", "55", vec![]),
            ("Solve[a x == b, x]", "{{x -> b/a}}", vec!["a != 0"]),
            ("D[Floor[x], x]", "0", vec!["!Element[x, Integers]"]),
            // An integral does not depend on single points, or on what was not known about its variable. It does depend on a
            // whole interval, and an antiderivative speaks about each point.
            ("Integrate[x/x, {x, -1, 1}]", "2", vec![]),
            ("Integrate[x/x, x]", "x", vec!["x != 0"]),
            ("Integrate[a/a, {x, 0, 1}]", "1", vec!["a != 0"]),
            // From 0 to 1 this has no value. A condition on x could not be shown to anybody, so there is no answer.
            ("Integrate[Floor[x]/Floor[x], {x, 0, 2}]", "Integrate[Floor[x]/Floor[x], {x, 0, 2}]", vec![]),
            ("Integrate[Floor[x]/Floor[x], {x, 1, 3}]", "2", vec![]),
            ("Integrate[Log[x]/Log[x], {x, 1/2, 2}]", "3/2", vec![]),
            ("Integrate[Floor[x]/Floor[x], x]", "x", vec!["Floor[x] != 0"]),
            ("Integrate[(b x + a)/(b x + a), {x, 0, 2}]", "2", vec!["a != 0 || b != 0"]),
            ("NIntegrate[If[x > 0, 1, 0], {x, -1, 1}]", "1.", vec![]),
            ("Product[Sin[x/k]/(x/k), {k, 1, 3, 2}]", "3 Sin[x] Sin[x/3]/x^2", vec![]),
            // Squares of singular values are eigenvalues, and those of exact matrices come from here.
            ("SingularValueList[{{3, 0}, {0, 4}}]", "{4, 3}", vec![]),
            ("SingularValueList[{{1, 2}, {3, 4}}]", "{Sqrt[15 + Sqrt[221]], Sqrt[15 - Sqrt[221]]}", vec![]),
            // Whether names are real does not decide an equation, only what is solved for.
            ("Solve[x^2 + 1 == 0, x]", "{{x -> -I}, {x -> I}}", vec![]),
            ("Solve[x^2 + 1 == 0, x, Reals]", "{}", vec![]),
            ("x^2 + 1 == 0", "x^2 + 1 == 0", vec![]),
            // A complex number is one thing here too.
            ("Solve[x^2 + 1 == 0, x] /. Complex[a_, b_] :> {a, b}", "{{x -> {0, -1}}, {x -> {0, 1}}}", vec![]),
            // What stayed a question has no parts.
            ("Length[Solve[Sin[x] + x^2 + E^x == 0, x]]", "Length[Solve[Sin[x] + x^2 + E^x == 0, x]]", vec![]),
            ("NIntegrate[0, {x, 0, 1}]", "0.", vec![]),
        ] {
            let mut k = kernel();
            let r = k.answer(&parse(q).unwrap(), Limits::default());
            let want = parse(value).unwrap();
            let want = k.answer(&want, Limits::default());
            assert_eq!(r.value().ok(), want.value().ok(), "{q}");
            let given: Vec<String> = r.conditions().iter().map(|c| c.pred.to_string()).collect();
            assert_eq!(given, conditions, "{q}");
        }
    });
}
/// A picture shows the formula as typed, with an open circle where a single point is missing.
#[test]
fn pictures_have_holes() {
    on_a_big_stack(|| {
        for (q, want) in [
            ("x^3/x", vec![vec![(0, 0)]]),
            ("y = (x^2-1)/(x-1)", vec![vec![(1, 2)]]),
            ("Solve[x^3/x==0,x]", vec![vec![(0, 0)]]),
            ("D[x^3/x,x]", vec![vec![(0, 0)], vec![(0, 0)]]),
            ("Limit[Sin[x]/x,x->0]", vec![vec![(0, 1)]]),
            ("Plot[1/x,{x,-1,1}]", vec![vec![]]),
            ("Plot[Abs[x]/x,{x,-1,1}]", vec![vec![]]),
            ("x^2", vec![vec![]]),
        ] {
            let mut k = kernel();
            let r = quod_bridge::reply::reply(&mut k, q).unwrap();
            let p = quod_bridge::beside::picture(&k, &r).unwrap();
            assert_eq!(p.holes.len(), p.curves.len());
            let near = |a: &(f64, f64), b: &(i32, i32)| (a.0 - b.0 as f64).abs() + (a.1 - b.1 as f64).abs() < 1e-6;
            assert!(p.holes.len() == want.len() && p.holes.iter().zip(&want).all(|(p, w)| p.len() == w.len() && p.iter().zip(w).all(|(a, b)| near(a, b))), "{q}: {:?}", p.holes);
        }
    });
}
/// What is said about solutions that are not real fits the list.
#[test]
fn the_note_about_real_solutions_fits() {
    on_a_big_stack(|| {
        let (only, more) = ("Only real solutions were searched for.", "There may be more solutions that are not real numbers.");
        for (q, want) in [("Solve[Cot[x]==0,x]", Some(only)), ("Solve[E^x==2,x]", Some(only)), ("Solve[Cosh[x]==0,x]", Some(more)), ("Solve[x^2==-4,x]", None)] {
            let r = quod_bridge::reply::reply(&mut kernel(), q).unwrap();
            let said: Vec<&str> = [only, more].into_iter().filter(|n| r.notes.iter().any(|m| m == n)).collect();
            assert_eq!(said, want.into_iter().collect::<Vec<_>>(), "{q}");
        }
    });
}
