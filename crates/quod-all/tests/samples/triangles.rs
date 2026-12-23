//! Triangles from their three sides. The template for a new area: every form of entry once, each with its tests.
use quod_area::{draw::{Picture, Way}, Area, Basis, Cx, Entry, No, Out, R, say};
use quod_expr::Expr;

pub const AREA: Area = Area::new("triangles", "Triangles", &[
    // A kind of value: how it is typed, samples for the checks, what its page shows, what its parts have to be
    Entry::value("Triangle", "a triangle").read(typed).formed(formed)
        .samples(&[("sides 3, 4, 5", "Triangle[3, 4, 5]"), ("sides 2, 3, 4", "Triangle[2, 3, 4]"), ("sides 1, 1, 1", "Triangle[1, 1, 1]")])
        .cards(&[("Picture", "TrianglePlot[#]"), ("Area", "TriangleArea[#]"), ("Perimeter", "TrianglePerimeter[#]"), ("Radius of the inscribed circle", "InscribedRadius[#]"), ("Right angle", "RightTriangleQ[#]")]),
    // Rust code. It rests on Machine, Sampled, Sourced or Exact; Exact needs a law or a citation, and a reader
    Entry::run("Triangle[a: Number, b: Number, c: Number] -> Triangle", "the triangle with these sides, the shortest first", Basis::Exact, triangle).cite("Euclid, Elements I.22").ask(&["triangle with sides {a}, {b} and {c}"])
        .examples(&[("Triangle[5, 3, 4]", "Triangle[3, 4, 5]"), ("triangle with sides 7, 8, 9", "Triangle[7, 8, 9]"), ("Triangle[1, 1, 2]", "refused longer together")]),
    // Defined by other functions: nothing to compute, works with letters where they do
    Entry::means("TrianglePerimeter[t: Triangle] -> Number", "the sum of the sides", "Part[t, 1] + Part[t, 2] + Part[t, 3]").ask(&["perimeter of {t}"])
        .examples(&[("perimeter of the triangle with sides 3, 4 and 5", "12")]),
    Entry::means("TriangleArea[t: Triangle] -> Number", "the area, by Heron's formula", "Sqrt[2 Part[t, 1]^2 Part[t, 2]^2 + 2 Part[t, 2]^2 Part[t, 3]^2 + 2 Part[t, 1]^2 Part[t, 3]^2 - Part[t, 1]^4 - Part[t, 2]^4 - Part[t, 3]^4]/4").ask(&["area of {t}"])
        .examples(&[("area of a triangle with sides 3, 4 and 5", "6"), ("TriangleArea[Triangle[1, 1, 1]]", "Sqrt[3]/4")]),
    Entry::means("InscribedRadius[t: Triangle] -> Number", "the radius of the largest circle inside", "2 TriangleArea[t]/TrianglePerimeter[t]").ask(&["(inradius|inscribed radius) of {t}"])
        .laws(&["InscribedRadius[t] < Part[t, 1]/2"]).examples(&[("inradius of the triangle with sides 3, 4 and 5", "1")]),
    Entry::means("RightTriangleQ[t: Triangle] -> Truth", "is one angle a right angle?", "Part[t, 1]^2 + Part[t, 2]^2 == Part[t, 3]^2").ask(&["is {t} right [angled]"])
        .examples(&[("RightTriangleQ[Triangle[3, 4, 5]]", "True"), ("RightTriangleQ[Triangle[2, 3, 4]]", "False")]),
    // A picture with a corner that can be pulled, and an option with its default
    Entry::run("TrianglePlot[t: Triangle, Labels -> Truth = True] -> Drawing", "a picture to scale; pull the corner to change the longest side", Basis::Machine, plot).ask(&["draw {t}"])
        .examples(&[
            ("Part[TrianglePlot[Triangle[3, 4, 5], Labels -> False], 1]", "{{\"area\", {{0., 0.}, {5., 0.}, {3.2, 2.4}}, \"faint\"}, {\"line\", {{0., 0.}, {5., 0.}, {3.2, 2.4}, {0., 0.}}, \"series1\", 2.}}"),
            ("Part[TrianglePlot[Triangle[3, 4, 5]], 3]", "{{{5., 0.}, {\"line\", {{4., 0.}, {6.9901, 0.}}, {4., 6.9901}}, Function[v, {\"#\" -> Triangle[3, 4, v]}]}}"),
            ("Part[TrianglePlot[Triangle[3, 4, 5]], 1, 3]", "{\"text\", {4.1, 1.2}, \"3\", \"ink\", 0}"),
        ]),
    // Several formulas over the same letters. Whatever is given, everything that follows is worked out
    Entry::system("RightTriangle", "a right triangle", &[("a", "leg", "Length"), ("b", "leg", "Length"), ("c", "hypotenuse", "Length"), ("s", "area", "Surface")], &["a^2 + b^2 == c^2", "s == a b/2"])
        .ask(&["right triangle|right-angled triangle"]).case(&[("a", "3"), ("b", "4")]).cite("Euclid, Elements I.47")
        .examples(&[("hypotenuse of a right triangle with legs 3 cm and 4 cm", "Quantity[5, \"cm\"]"), ("SolveFor[\"RightTriangle\", {\"leg a\" -> 5, \"hypotenuse\" -> 13}]", "{\"leg b\" -> 12, \"area\" -> 30}"), ("SolveFor[\"RightTriangle\", \"leg a\", {\"leg b\" -> 5, \"hypotenuse\" -> 3}]", "refused fits these values")]),
    // Known by name, refused with a sentence until somebody writes it
    Entry::planned("CircumscribedRadius[t: Triangle] -> Number", "the radius of the circle through the corners").ask(&["circumradius of {t}"]),
]).languages(&[("de", "TrianglePerimeter\tdie Summe der Seiten\tumfang von {t}\n")]);

/// `sides 3, 4, 5`
fn typed(t: &str) -> Option<Expr> {
    let v: Vec<Expr> = t.strip_prefix("sides ")?.split(',').map(|s| quod_area::unit::exact(s.trim())).collect::<Option<_>>()?;
    (v.len() == 3).then(|| Expr::call("Triangle", v))
}
/// Three fractions in order, of which two are longer together than the third.
fn formed(e: &Expr) -> bool {
    let v: Vec<_> = e.args().iter().filter_map(Expr::as_rat).collect();
    v.len() == 3 && e.len() == 3 && v[0] > 0.into() && v[0] <= v[1] && v[1] <= v[2] && &v[0] + &v[1] > v[2]
}
fn triangle(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut v) = a.iter().map(Expr::as_rat).collect::<Option<Vec<_>>>() else {
        return cx.refuse(No::Unsupported, "The sides have to be fractions or whole numbers");
    };
    v.sort();
    let e = Expr::call("Triangle", v.into_iter().map(Expr::rat).collect());
    if formed(&e) { Ok(Out::Done(e)) } else { cx.refuse(No::Undefined, "There is no such triangle: two sides have to be longer together than the third") }
}
fn plot(cx: &mut Cx, t: &[Expr]) -> R {
    cx.spend(1000)?;
    let [a, b, c] = [0, 1, 2].map(|k| quod_area::draw::num(&t[0].args()[k]).unwrap_or(1.0));
    let x = (b * b + c * c - a * a) / (2.0 * c);
    let y = (b * b - x * x).max(0.0).sqrt();
    let edge = 0.1 * c;
    let mut p = Picture::new([-edge, a + b + edge], [-edge, b + edge]).area([[0.0, 0.0], [c, 0.0], [x, y]], "faint").line([[0.0, 0.0], [c, 0.0], [x, y], [0.0, 0.0]], "series1", 2.0);
    if t[1].is_sym("True") {
        for (at, k) in [([(c + x) / 2.0, y / 2.0], 0), ([x / 2.0, y / 2.0], 1), ([c / 2.0, 0.0], 2)] {
            p = p.text(at, t[0].args()[k].to_string(), "ink", 0);
        }
    }
    let far = b + 0.9967 * a;
    let other = Expr::call("Triangle", vec![t[0].args()[0].clone(), t[0].args()[1].clone(), Expr::sym("v")]);
    let p = p.say(say!("A triangle with the sides {a}, {b} and {c}", a = t[0].args()[0], b = t[0].args()[1], c = t[0].args()[2]));
    Ok(Out::Done(p.handle([c, 0.0], Way::Line([[b, 0.0], [far, 0.0]], [b, far]), &["v"], &[("#", other)]).done()))
}
