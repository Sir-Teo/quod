//! Dates on an axis, circles with a size, rings and legends: what stands in the picture, against numbers worked out by hand
//! or by Python's datetime.
use quod_graphics::{draw, scene::*, ticks, Options, Request, Theme};

fn of(src: &str) -> Result<Scene, String> {
    draw(&quod_expr::parse(src).expect(src), &Request::default())
}
fn flat(src: &str) -> Scene2 {
    match of(src).unwrap_or_else(|e| panic!("{src}: {e}")).view { View::Flat(f) => f, _ => panic!("{src}: not flat") }
}
fn dots(f: &Scene2) -> Vec<(Vec<P2>, f64, Vec<String>)> {
    f.items.iter().filter_map(|i| if let Item::Dots { pts, size, labels, .. } = i { Some((pts.clone(), *size, labels.clone())) } else { None }).collect()
}
#[test]
fn the_calendar_counts_every_day() {
    // Python: (date(...) - date(1970, 1, 1)).days
    for ((y, m, d), n) in [((1970, 1, 1), 0), ((2000, 3, 1), 11017), ((2024, 2, 29), 19782), ((1900, 3, 1), -25508), ((1, 1, 1), -719162), ((9999, 12, 31), 2932896)] {
        assert_eq!((ticks::day(y, m, d), ticks::civil(n)), (n, (y, m, d)));
    }
    let long = |y: i64, m: i64| match m { 2 => 28 + i64::from(y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)), 4 | 6 | 9 | 11 => 30, _ => 31 };
    let (mut y, mut m, mut d) = (-10, 1, 1);
    for n in ticks::day(-10, 1, 1).. {
        assert_eq!(ticks::civil(n), (y, m, d));
        d += 1;
        if d > long(y, m) { (d, m) = (1, m + 1) }
        if m > 12 { (m, y) = (1, y + 1) }
        if y > 2500 { break }
    }
}
#[test]
fn ticks_stand_where_something_begins() {
    let day = |y, m, d| ticks::day(y, m, d) as f64;
    for (lo, hi, n, want) in [
        (day(2024, 1, 1), day(2024, 1, 5), 5.0, "1 Jan 2024|2 Jan|3 Jan|4 Jan|5 Jan"),
        (day(2023, 12, 30), day(2024, 1, 3), 5.0, "30 Dec 2023|31 Dec|1 Jan 2024|2 Jan|3 Jan"),
        // Mondays
        (day(2024, 2, 20), day(2024, 3, 20), 5.0, "26 Feb 2024|4 Mar|11 Mar|18 Mar"),
        (day(2023, 10, 20), day(2024, 4, 2), 6.0, "Nov 2023|Dec|Jan 2024|Feb|Mar|Apr"),
        (day(2022, 1, 1), day(2024, 1, 1), 5.0, "Jan 2022|Jul|Jan 2023|Jul|Jan 2024"),
        (day(1995, 6, 1), day(2024, 1, 1), 6.0, "2000|2005|2010|2015|2020"),
        (day(1700, 6, 1), day(2024, 1, 1), 4.0, "1800|1900|2000"),
        (day(2024, 3, 5) + 0.51, day(2024, 3, 6) + 0.3, 4.0, "5 Mar 2024 18:00|6 Mar|06:00"),
        (day(2024, 3, 5) + 0.5, day(2024, 3, 5) + 0.525, 4.0, "5 Mar 2024 12:00|12:10|12:20|12:30"),
    ] {
        let got: Vec<String> = ticks::date(lo, hi, n).into_iter().map(|t| t.label).collect();
        assert_eq!(got.join("|"), want);
    }
    // Every tick of a long or a short time is in the picture, and there are not too many
    for w in [0.001, 0.02, 0.7, 3.0, 40.0, 200.0, 900.0, 5e3, 1e5, 3e6] {
        for lo in [-7e5, -3.3, 0.0, 19_787.4] {
            let t = ticks::date(lo, lo + w, 6.0);
            assert!((1..=14).contains(&t.len()) || w < 0.002, "{w} {lo}: {}", t.len());
            assert!(t.windows(2).all(|p| p[0].at < p[1].at) && t.iter().all(|t| t.at >= lo - 1e-6 && t.at <= lo + w + 1e-6), "{w} {lo}");
        }
    }
}
#[test]
fn data_with_dates_have_an_axis_of_dates() {
    let days = [19_723.0, 19_724.5, 19_754.0];
    for src in [
        "DateListPlot[{{{2024, 1, 1}, 5}, {{2024, 1, 2, 12, 0, 0}, 7}, {{2024, 2, 1}, 6}}]",
        "DateListPlot[{{\"2024-01-01\", 5}, {\"2024-01-02 12:00\", 7}, {\"2024-02\", 6}}]",
        "ListLinePlot[{{DateObject[{2024, 1, 1}], 5}, {DateObject[{2024, 1, 2, 12, 0, 0}], 7}, {DateObject[{2024, 2, 1}], 6}}]",
        // In the order of time
        "DateListPlot[{{\"2024-02-01\", 6}, {\"2024-01-01\", 5}, {\"2024-01-02 12:00\", 7}}]",
        "DateListPlot[TimeSeries[{DateObject[{2024, 1, 1}], DateObject[{2024, 1, 2, 12, 0, 0}], DateObject[{2024, 2, 1}]}, {5, 7, 6}, {}]]",
    ] {
        let f = flat(src);
        assert!(f.x.date && !f.y.date, "{src}");
        assert_eq!(dots(&f)[0].0, [[days[0], 5.0], [days[1], 7.0], [days[2], 6.0]], "{src}");
    }
    let f = flat("DateListPlot[{5, 7, 6}, {{2024, 1, 31}, Automatic, \"Week\"}]");
    assert_eq!(dots(&f)[0].0.iter().map(|p| p[0]).collect::<Vec<_>>(), [19_753.0, 19_760.0, 19_767.0]);
    let f = flat("DateListPlot[{{5, 7}, {6, 1}}, {{2023, 12, 1}, Automatic, \"Month\"}, PlotLegends -> {\"a\", \"b\"}]");
    assert_eq!((dots(&f)[1].0.clone(), f.legend.len()), (vec![[19_692.0, 6.0], [19_723.0, 1.0]], 2));
    let f = flat("DateListPlot[{5, 7, 6}, {2024, 1, 1}, PlotRange -> {{\"2024-01-01\", \"2024-01-03\"}, {0, 10}}]");
    assert_eq!((f.x.lo, f.x.hi, f.y.hi), (19_723.0, 19_725.0, 10.0));
    for (src, part) in [
        ("DateListPlot[{{2020, 5}, {2021, 6}}]", "needs a day"), ("DateListPlot[{{{2024, 2, 30}, 5}, {{2024, 1, 2}, 7}}]", "is no date"), ("DateListPlot[{5, 7}, {{2024, 1, 31}, Automatic, \"Month\"}]", "Not every month"),
        ("DateListPlot[{5, 7}, {{2024, 1, 1}, Automatic, \"Moon\"}]", "Moon"), ("ListLogLinearPlot[{{DateObject[{2024, 1, 1}], 5}}]", "no logarithmic scale"), ("Show[DateListPlot[{5, 7}, {2024, 1, 1}], ListPlot[{1, 2}]]", "has numbers"),
    ] {
        let e = of(src).err().unwrap_or_else(|| panic!("{src} is drawn"));
        assert!(e.contains(part), "{src}: {e}");
    }
    assert!(of("DateListPlot[{5, 7}, {2024, 1, 1}]").expect("a picture").json().contains("\"date\":true"));
}
#[test]
fn a_chart_of_a_table_has_dates_too() {
    let t = "Chart[Tabular[{{\"day\", \"date\", \"\", {DateObject[{2024, 1, 1}], DateObject[{2024, 1, 2}], DateObject[{2024, 1, 5}]}, {}}, {\"a\", \"number\", \"\", {3, 8, 2}, {}}}, {\"rows\" -> 3}], {\"x\" -> \"day\", \"y\" -> \"a\"}, {@}, {}]";
    for l in ["\"points\"", "\"line\"", "\"bars\""] {
        let f = flat(&t.replace('@', l));
        assert!(f.x.date && f.x.lo < 19_723.0 && f.x.hi > 19_727.0, "{l}");
    }
    let View::Flat(f) = of(&t.replace('@', "\"bars\"")).expect("a chart").view else { panic!("flat") };
    assert!(f.items.iter().any(|i| matches!(i, Item::Bars { bars, .. } if bars[2].2 == "5 Jan 2024: 2")));
}
#[test]
fn the_area_of_a_circle_is_the_third_number() {
    let f = flat("BubbleChart[{{1, 2, 1}, {4, 5, 16}, {2, 2, 4}}]");
    let d = dots(&f);
    // The largest is drawn first and lies below the others
    assert_eq!(d.iter().map(|d| d.0[0]).collect::<Vec<_>>(), [[4.0, 5.0], [2.0, 2.0], [1.0, 2.0]]);
    assert!((d[0].1 / d[2].1 - 4.0).abs() < 1e-12 && (d[1].1 / d[2].1 - 2.0).abs() < 1e-12);
    // A whole circle fits at the edge: 640 pixels are the least room that its axis has
    assert!((f.x.hi - 4.0) / (f.x.hi - f.x.lo) * 560.0 > d[0].1);
    assert_eq!(flat("BubbleChart[{{{1, 2, 3}}, {{2, 3, 4}}}, ChartLegends -> {\"a\", \"b\"}]").legend.len(), 2);
    for (src, part) in [("BubbleChart[{{1, 2, -3}}]", "negative"), ("BubbleChart[{{1, 2}}]", "three numbers"), ("BubbleChart[{{1, 2, 0}}]", "size 0")] {
        let e = of(src).err().unwrap_or_else(|| panic!("{src} is drawn"));
        assert!(e.contains(part), "{src}: {e}");
    }
}
#[test]
fn a_ring_is_a_pie_with_a_hole() {
    let part = |src: &str| flat(src).items.iter().find_map(|i| if let Item::Pie { parts, hole } = i { Some((parts.iter().map(|p| p.share).collect::<Vec<_>>(), *hole)) } else { None }).expect("a pie");
    assert_eq!(part("PieChart[{3, 1}]"), (vec![0.75, 0.25], 0.0));
    assert_eq!(part("RingChart[{3, 1}, ChartLabels -> {\"a\", \"b\"}]"), (vec![0.75, 0.25], 0.55));
}
#[test]
fn names_of_curves_and_points() {
    for (src, want) in [
        ("Legended[Plot[Sin[x], {x, 0, 6}], \"sine\"]", &["sine"][..]), ("Legended[Plot[{Sin[x], Cos[x]}, {x, 0, 6}, PlotStyle -> Red], {\"s\", \"c\"}]", &["s", "c"]), ("Plot[{Legended[Sin[x], \"s\"], Tooltip[Cos[x], \"c\"]}, {x, 0, 6}]", &["s", "c"]),
        ("Plot[Legended[Sin[x], \"s\"], {x, 0, 6}]", &["s"]), ("ListLinePlot[{Legended[{1, 2}, \"a\"], Legended[{3, 1}, \"b\"]}]", &["a", "b"]), ("Legended[BarChart[{{1, 2}, {3, 4}}], {\"a\", \"b\"}]", &["a", "b"]), ("Plot[Tooltip[{Sin[x], Cos[x]}], {x, 0, 6}, PlotLegends -> None]", &[]),
    ] {
        assert_eq!(flat(src).legend.iter().map(|l| &l.1[..]).collect::<Vec<_>>(), want, "{src}");
    }
    let f = flat("ListPlot[{Tooltip[{1, 2}, \"a\"], {2, 3}, Tooltip[{3, 1}, \"c\"]}]");
    assert_eq!(dots(&f)[0], (vec![[1.0, 2.0], [2.0, 3.0], [3.0, 1.0]], 4.0, vec!["a".into(), String::new(), "c".into()]));
    assert!(of("Legended[Graphics[{Disk[]}], \"a\"]").err().is_some_and(|e| e.contains("no series")));
}
#[test]
fn a_picture_with_one_theme_has_plain_colours() {
    let s = of("Plot[{Sin[x], Cos[x]}, {x, 0, 6}, PlotStyle -> {Red, Automatic}, PlotLegends -> {\"a\", \"b\"}]").expect("a picture");
    for theme in [Theme::Light, Theme::Dark] {
        let t = s.svg(&Options { theme, ..Options::default() });
        assert!(!t.contains("var("), "{}", &t[t.find("var(").unwrap_or(0)..][..60]);
        // The red of the palette and its orange, which are the pens of the two curves
        let (red, orange) = if theme == Theme::Light { ("stroke=\"#ec4647\"", "stroke=\"#f47230\"") } else { ("stroke=\"#eb6263\"", "stroke=\"#e76624\"") };
        assert!(t.contains(red) && t.contains(orange));
    }
    assert!(s.svg(&Options::default()).contains("var(--s1)"));
}
#[test]
fn a_logarithmic_scale_says_what_it_cannot_show() {
    assert!(of("LogPlot[x, {x, -1, 1}]").expect("a picture").notes.iter().any(|n| n.contains("is 0 or negative")));
    assert!(of("LogPlot[Exp[x], {x, -1, 1}]").expect("a picture").notes.is_empty());
}
#[test]
fn no_name_of_a_bar_is_missing() {
    let s = of("BarChart[{900, 400, 300, 120, 50}, ChartLabels -> {\"rent\", \"food\", \"transportation\", \"entertainment\", \"savings\"}]").expect("a chart");
    let small = s.svg(&Options { width: 380.0, ..Options::default() });
    assert!(small.contains(">rent<") && small.contains(">savings<") && small.contains(">enterta") && small.contains("…<"));
    let large = s.svg(&Options { width: 900.0, ..Options::default() });
    assert!(large.contains(">entertainment<") && !large.contains('…'));
}
