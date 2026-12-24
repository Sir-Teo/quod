//! What the forms of numbers write, against a table that Python made (tests/format.py), and trees of boxes worked out by hand.
use area_layout::{number::Form, AREA};
use quod_area::{layout::{Boxes, Look}, Body};
use quod_expr::parse;

#[test]
fn numbers_are_written_as_python_writes_them() {
    let (mut n, mut bad) = (0, vec![]);
    for l in include_str!("format.tsv").lines().filter(|l| !l.starts_with('#')) {
        let (call, want) = l.split_once('\t').expect("call, tab, text");
        let (x, f) = Form::read(&parse(call).expect(call)).expect(call);
        // Outside of the program nobody has worked out a fraction yet
        let part = |t: &str| t.trim().parse::<i64>().ok();
        let x = call.split(['[', ',']).nth(1).and_then(|t| t.split_once('/')).and_then(|(a, b)| Some(quod_expr::Expr::frac(part(a)?, part(b)?))).unwrap_or(x);
        let (t, k) = f.write(&x).expect(call);
        let got = match k { None => t, Some(k) if k < 0 => format!("{t} × 10^({k})"), Some(k) => format!("{t} × 10^{k}") };
        n += 1;
        if got != want { bad.push(format!("{call}: {got:?}, and Python says {want:?}")) }
    }
    assert!(bad.is_empty(), "{} of {n}\n{}", bad.len(), bad.join("\n"));
    assert!(n > 400);
}
fn boxes(t: &str) -> Result<Boxes, String> {
    let e = parse(t).expect(t);
    let k = AREA.entries.iter().find(|k| Some(k.sig) == e.head_name()).expect("an entry");
    let Body::Kind(k) = k.body else { panic!("no kind") };
    k.boxes.expect("a layout")(&e).ok_or_else(|| k.why.expect("a reason")(&e).expect("a sentence"))
}
#[test]
fn what_is_not_supported_is_refused_by_its_name() {
    for (t, part) in [
        ("Style[x, Blurry]", "Blurry"), ("Style[x, FontWeight -> 9]", "FontWeight -> 9"), ("Framed[x, Background -> Red]", "Background"), ("TableForm[{{1, 2}}, TableDepth -> 1]", "TableDepth"),
        ("NumberForm[2.5, 3, ScientificNotationThreshold -> 3]", "ScientificNotationThreshold"), ("Column[{1, 2}, Dividers -> 3]", "Dividers"), ("MatrixForm[{{1}}, TableHeadings -> Automatic]", "TableForm has"),
        ("TableForm[{{1, 2}}, TableHeadings -> {{\"a\", \"b\"}, None}]", "2 headings for 1 place"), ("NumberForm[2.5, 0]", "number of digits"), ("Row[5]", "Row[{"),
        ("StringForm[\"`2`\", 5]", "is 1 value here"), ("StringForm[\"`x`\", 5]", "number of a value"), ("StringForm[\"`1\", 5]", "in pairs"), ("Tooltip[5, 6, 7]", "Tooltip[x, "),
    ] {
        let e = boxes(t).expect_err(t);
        assert!(e.contains(part), "{t}: {e}");
    }
}
#[test]
fn trees_of_boxes() {
    let red = boxes("Style[\"a\", Red, Bold]").expect("a style");
    assert!(matches!(red, Boxes::Look(Look { bold: true, italic: false, colour, .. }, _) if colour != ""));
    let Ok(Boxes::Grid(g)) = boxes("TableForm[{{1, 2}, {3, 4}, {5, 6}}, TableHeadings -> {{\"p\", \"q\", \"r\"}, {\"x\", \"y\"}}]") else { panic!("no grid") };
    // A corner that is empty, three rows below it
    assert_eq!((g.rows.len(), g.rows[0].len(), g.head, g.stub), (4, 3, true, true));
    assert_eq!(g.rows[0][0], Boxes::Text(String::new()));
    let Ok(Boxes::Grid(g)) = boxes("Multicolumn[{1, 2, 3, 4, 5}, 2]") else { panic!("no grid") };
    // 1 4 / 2 5 / 3
    assert_eq!(g.rows.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2, 1]);
    assert_eq!(g.rows[1][1], Boxes::Of(quod_expr::Expr::from(5)));
    let Ok(Boxes::Grid(g)) = boxes("StringForm[\"`1` of ``\", 7, 8]") else { panic!("no row") };
    assert_eq!(g.rows, [vec![Boxes::Of(quod_expr::Expr::from(7)), Boxes::Text(" of ".into()), Boxes::Of(quod_expr::Expr::from(8))]]);
}
/// Written by hand after Lamport's book.
#[test]
fn formulas_for_latex() {
    for (e, want) in [("x^2/3", "\\frac{{x}^{2}}{3}"), ("Sqrt[a + 1]", "\\sqrt{a+1}"), ("{{1, 2}, {3, 4}}", "\\left[\\begin{matrix}1&2\\\\3&4\\end{matrix}\\right]"), ("alpha <= Pi", "\\alpha \\le \\pi ")] {
        assert_eq!(boxes(&format!("TeXForm[{e}]")), Ok(Boxes::Text(want.into())));
    }
}
