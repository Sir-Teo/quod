//! The .quod format and the way through other formats.
use quod_notebook::*;

struct Rnd(u64);
impl Rnd {
    fn n(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }
    /// Text full of everything that could confuse the reader.
    fn text(&mut self) -> String {
        const BITS: &[&str] = &["a", " ", "\n", "\n\n", "---", "--- code c9", "\\---", "\\\\--- x", ":", "key: v", "  |", "\t", "\"", "=", "é∫😀", "```", "#", "x^2", "-", "\\", "output", "| ", "&lt;", "</script>"];
        (0..self.n(9)).map(|_| BITS[self.n(BITS.len())]).collect()
    }
    fn some(&mut self) -> Option<String> {
        (self.n(3) == 0).then(|| self.text())
    }
    fn list(&mut self) -> Vec<String> {
        (0..self.n(3)).map(|_| self.text()).collect()
    }
    fn notebook(&mut self) -> Notebook {
        let mut n = Notebook { title: self.text(), mode: if self.n(2) == 0 { Mode::Reactive } else { Mode::Sequential }, ..Notebook::default() };
        for k in 0..self.n(3) {
            n.meta.push((format!("k{k}"), self.text()));
        }
        for _ in 0..self.n(7) {
            let kind = match self.n(7) {
                0 => Kind::Text,
                1 => Kind::Heading(self.n(6) as u8 + 1),
                2 | 3 => Kind::Code,
                4 => Kind::Ask,
                5 => Kind::Slider,
                _ => Kind::Other("sketch".into()),
            };
            let t = self.text();
            let c = n.push(kind, t);
            for k in 0..self.n(3) {
                c.attrs.push((format!("at-{k}"), self.text()));
            }
            for _ in 0..self.n(3) {
                let mut o = Output { result: self.some(), words: self.some(), decimal: self.some(), error: self.some(), conditions: self.list(), notes: self.list(), printed: self.list(), sources: self.list(), record: self.some(), ..Output::default() };
                if self.n(3) == 0 {
                    o.grade = "proved".into();
                    o.reason = "Because\nof this".into();
                    let y = (0..5).map(|k| (k != 2).then(|| (self.n(2000) as f64 - 1000.0) * 10f64.powi(self.n(40) as i32 - 20))).collect();
                    o.graph = Some(Graph { x: "x".into(), from: -1.5, to: 1e10, curves: vec![(self.text(), y)] });
                }
                if !o.is_empty() {
                    c.outputs.push(o);
                }
            }
            if self.n(2) == 0 {
                c.label = Some(self.n(99) as u32);
                c.stamp = Some("00ff".into());
            }
        }
        n
    }
}

#[test]
fn quod_files_round_trip_exactly() {
    let mut r = Rnd(7);
    for _ in 0..3000 {
        let n = r.notebook();
        let t = write(&n, Outputs::Keep);
        let m = parse(&t).unwrap_or_else(|e| panic!("{e}\n{t}"));
        assert_eq!(m, n, "\n{t}");
        assert_eq!(write(&m, Outputs::Keep), t);
        // The outputs can live in a file of their own
        let mut s = parse(&write(&n, Outputs::Omit)).unwrap();
        assert!(attach_outputs(&mut s, &write_outputs(&n)).unwrap().is_empty());
        assert_eq!(s, n);
    }
}
#[test]
fn jupyter_round_trips_exactly() {
    let mut r = Rnd(11);
    for _ in 0..500 {
        let mut n = r.notebook();
        // Jupyter has no place for leading # in a heading or a number without a run
        n.cells.retain(|c| !matches!(c.kind, Kind::Heading(_)) || !c.source.starts_with(['#', ' ', '\n', '\t']));
        n.cells.iter_mut().filter(|c| !c.kind.runs()).for_each(|c| {
            c.forget();
            c.label = None;
        });
        let t = export::to_ipynb(&n);
        let m = import("a.ipynb", &t).unwrap();
        assert_eq!(m.notebook, n, "\n{t}");
    }
}
#[test]
fn hand_written_files() {
    let (n, notes) = parse_with_notes("quod notebook 1\r\ntitle: Hi\r\nauthor: Ann\r\n--- code\r\nx = 1\r\n--- text t1 look=wide mood=\"a \\\"b\\\"\"\r\nhello\r\n\r\n\r\n--- code c1\r\ny\r\n--- output zz\r\nresult: 3").unwrap();
    let v: Vec<(&str, &str)> = n.cells.iter().map(|c| (c.id.as_str(), c.source.as_str())).collect();
    assert_eq!(v, [("c1", "x = 1"), ("t1", "hello\n"), ("c2", "y")]);
    assert_eq!((n.title.as_str(), &n.meta[0]), ("Hi", &("author".to_string(), "Ann".to_string())));
    assert_eq!((n.cells[1].attr("look"), n.cells[1].attr("mood")), (Some("wide"), Some("a \"b\"")));
    assert_eq!(notes.len(), 2);
    assert!(notes[0].contains("Two cells were called c1") && notes[1].contains("“zz”"));
}
/// A file as it was written before answers had sources and records.
#[test]
fn files_from_before_records_open_and_stay_as_they_are() {
    let old = "quod notebook 1\ntitle: Old\n\n--- code c1\n1/x*x\n\n--- output c1\nresult: 1\ngrade: enclosed\nreason: Bounds\nwhen: x != 0\n";
    let (n, notes) = parse_with_notes(old).unwrap();
    let o = &n.cells[0].outputs[0];
    assert_eq!((o.result.as_deref(), &o.grade[..], &o.conditions[..]), (Some("1"), "enclosed", &["x != 0".to_string()][..]));
    assert!(notes.is_empty() && o.sources.is_empty() && o.record.is_none());
    assert!(!write(&n, Outputs::Keep).contains("record:"));
}
#[test]
fn unreadable_files_say_why() {
    for (t, m) in [
        ("", "not a Quod notebook"),
        ("hello", "not a Quod notebook"),
        ("quod notebook", "format version"),
        ("quod notebook 2", "newer"),
        ("quod notebook 1\nnonsense", "Line 2"),
        ("quod notebook 1\n--- code c1 a", "Line 2"),
        ("quod notebook 1\n--- code c1 a=\"b", "never closed"),
        ("quod notebook 1\n--- code c1\n\n--- output c1\nfoo", "Line 5"),
        ("quod notebook 1\n--- code c1\n\n--- output c1\ngraph: 1 x", "Unreadable graph"),
        ("quod notebook 1\n--- code c1\n\n--- output c1\nvalues: 1 2", "Unreadable graph"),
    ] {
        let e = parse(t).unwrap_err();
        assert!(e.contains(m), "{t:?}: {e}");
    }
}
#[test]
fn a_change_in_one_cell_is_a_change_in_one_place() {
    let mut n = Notebook::new("N");
    for k in 0..20 {
        n.push(Kind::Code, format!("x{k} = {k}"));
    }
    let a = write(&n, Outputs::Keep);
    n.cells[7].source = "x7 = 700".into();
    let b = write(&n, Outputs::Keep);
    assert_eq!(a.lines().zip(b.lines()).filter(|(a, b)| a != b).count(), 1);
}
fn sample() -> Notebook {
    let mut n = Notebook::new("Sums & limits");
    n.push(Kind::Heading(1), "Sums");
    n.push(Kind::Text, "A **bold** claim: $\\sum_{k=1}^n k$ costs 100% & more.\n\n- one\n- two");
    let c = n.push(Kind::Code, "Sum[k, {k, 1, n}]");
    c.label = Some(1);
    c.outputs.push(Output { result: Some("n*(n + 1)/2".into()), grade: "proved".into(), reason: "Induction on the upper limit".into(), conditions: vec!["n >= 0".into()], ..Output::default() });
    n.push(Kind::Ask, "integrate x^2");
    n.push(Kind::Slider, "a = 1 from 0 to 5 step 1");
    let c = n.push(Kind::Code, "Plot[1/x, {x, -1, 1}]");
    let y: Vec<Option<f64>> = (0..=200).map(|k| (k != 100).then(|| 1.0 / (k as f64 / 100.0 - 1.0))).collect();
    c.outputs.push(Output { graph: Some(Graph { x: "x".into(), from: -1.0, to: 1.0, curves: vec![("1/x".into(), y)] }), ..Output::default() });
    n.push(Kind::Code, "1/0").outputs.push(Output::error("Division by <zero>"));
    n
}
#[test]
fn markdown_keeps_the_cells() {
    let n = sample();
    let t = export::to_markdown(&n);
    assert!(t.contains("$$\n") && t.contains("*Proved. Induction on the upper limit.*") && t.contains("**Error:**"));
    let m = import("a.md", &t).unwrap().notebook;
    let v = |n: &Notebook| n.cells.iter().map(|c| (c.kind.clone(), c.source.clone())).collect::<Vec<_>>();
    assert_eq!((v(&m), &m.title), (v(&n), &n.title));
}
#[test]
fn latex_and_html() {
    let n = sample();
    let t = export::to_latex(&n);
    for s in ["\\title{Sums \\& limits}", "\\textbf{bold}", "$\\sum_{k=1}^n k$ costs 100\\% \\& more", "\\begin{itemize}", "\\item two", "\\emph{Proved. Induction", "\\begin{verbatim}\nintegrate x^2", "\\textless{}zero", "plot coordinates"] {
        assert!(t.contains(s), "{s}\n{t}");
    }
    assert_eq!(t.matches("\\begin{").count(), t.matches("\\end{").count());
    let h = export::to_html(&n);
    for s in ["<title>Sums &amp; limits</title>", "<svg", "<math", "class=\"claim proved\"", "Division by &lt;zero&gt;", "In[1]"] {
        assert!(h.contains(s), "{s}");
    }
    // The pole splits the curve: two strokes, no line across
    assert_eq!(h.split("stroke=\"#257de0\"").next().unwrap().rsplit("<path").next().unwrap().matches('M').count(), 2);
    assert!(!h.contains("<script"));
}
