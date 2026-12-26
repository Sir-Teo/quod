use quod_facts::*;
use quod_num::Rat;

fn ok(q: &str) -> FactAnswer {
    match ask(q) {
        Some(Ok(a)) => a,
        x => panic!("{q}: {:?}", x.map(|r| r.map(|a| a.text))),
    }
}
fn err(q: &str) -> String {
    match ask(q) {
        Some(Err(e)) => e,
        x => panic!("{q}: {:?}", x.map(|r| r.map(|a| a.text))),
    }
}
fn text(q: &str, t: &str) {
    assert_eq!(ok(q).text, t, "{q}");
}
fn n(s: &str) -> Rat {
    Rat::parse(s).unwrap()
}

#[test]
fn the_ten_examples() {
    assert!(ok("population of France").text.ends_with(" people"));
    assert!(ok("gdp per capita of japan").text.ends_with(" US$"));
    text("molar mass of glucose", "180.16 g/mol");
    text("balance C3H8 + O2 -> CO2 + H2O", "C3H8 + 5 O2 -> 3 CO2 + 4 H2O");
    text("atomic number of gold", "79");
    text("mass of the earth", "5.97217 × 10^24 kg");
    text("gravitational constant", "6.67430(15) × 10^-11 m^3/(kg*s^2)");
    text("capital of Australia", "Canberra");
    assert!(ok("compare population of india and china").text.starts_with("India has 1.0"));
    text("density of iron", "7.874 g/cm^3");
}

#[test]
fn one_question_many_wordings() {
    let same = |qs: &[&str]| {
        let a = ok(qs[0]);
        for q in qs {
            let b = ok(q);
            assert_eq!((&a.text, &a.reading), (&b.text, &b.reading), "{q}");
        }
    };
    same(&[
        "population of France", "population france", "France population", "What is the population of France?", "what's the population of france", "france's population", "POPULATION OF FRANCE",
        "how many people live in France?", "How many people are in france", "the population of france", "current population of france", "number of people in france", "population of  france ?",
        "tell me the population of france please", "population of FRA", "What is France’s population?",
    ]);
    same(&["capital of brazil", "what is the capital of Brazil?", "Brazil capital", "brazil's capital city", "which city is the capital of brazil"]);
    same(&["gdp per capita of the USA", "GDP per capita of United States", "us gdp per capita", "gdp per person in america", "How rich is the United States?"]);
    same(&["speed of light", "what is the speed of light", "the speed of light?", "speed of light in vacuum", "value of the speed of light"]);
    same(&["planck constant", "Planck's constant", "plancks constant", "what is planck’s constant"]);
    same(&["molar mass of water", "molar mass of H2O", "molecular weight of H2O", "H2O molar mass", "what is the molar mass of water?", "molar mass of H₂O"]);
    same(&["melting point of gold", "gold melting point", "at what temperature does gold melt?", "what is the melting point of Au"]);
    same(&["mass of mars", "how heavy is Mars?", "how much does mars weigh", "mars mass", "mass of planet mars"]);
    same(&["orbital period of mars", "how long is a year on Mars?"]);
    same(&["distance between paris and tokyo", "distance from paris to tokyo", "how far is paris from tokyo"]);
    same(&["neighbours of austria", "which countries border Austria?", "neighboring countries of austria", "what countries does austria border"]);
    same(&["population of japan in 1990", "japan population 1990", "what was the population of japan in 1990?", "1990 population of japan"]);
}

#[test]
fn leaves_other_questions_alone() {
    for q in [
        "", " ", "?", "x", "2+2", "integrate x^2", "integrate sin(x) from 0 to pi", "derivative of x^3", "solve x^2 = 4", "x^2 + y^2 = 25", "area of a circle", "area of circle with radius 3",
        "area under the curve y = x^2", "area of a triangle with sides 3 4 5", "radius of convergence of sum x^n/n!", "volume of a sphere", "surface area of a sphere", "population variance of 1,2,3",
        "population standard deviation {1,2,3}", "density of the normal distribution", "density of primes", "balance sheet", "capital letters", "capital gains tax", "period of sin(x)", "period of 1/7",
        "order of the group S5", "group", "group theory", "block matrix inverse", "mass", "weight", "mean of 1,2,3", "distance between (1,2) and (3,4)", "distance between points", "x -> x + 1",
        "C1 -> C2", "a -> b", "A -> B", "P + Q -> R", "N -> O", "f[x_] := x^2", "Sin[x] /. x -> Pi", "x /. {x -> 2}", "Table[n, {n, 5}]", "a + b = c", "K + L = M", "P V = n R T", "E = m c^2", "F = m a",
        "V = I R", "H = U + P V", "CO2 = 44", "pi", "e", "i", "c", "G", "h", "k", "golden ratio", "Catalan's constant", "eccentricity of the ellipse x^2/4+y^2=1", "graph of y = x", "formula for the area of a circle",
        "quadratic formula", "binomial formula", "who is the president of france", "weather in paris", "what is love", "mean temperature", "10 g", "5 g to kg", "3 kg + 2 kg", "10 kg of apples", "symbol",
        "convert 5 miles to km", "prime factors of 60", "72 factorial", "element", "is 7 prime", "limit of 1/x", "growth of bacteria", "gravity", "length of a vector", "temperature", "Element[x, Reals]",
        "diameter of a graph", "diameter of circle with area 5", "phase of 1+i", "phase portrait", "language", "x language", "tilt", "GDP", "population", "state", "block", "20% of 50", "hello", "1", "in", "us",
    ] {
        if let Some(r) = ask(q) {
            panic!("{q}: {:?}", r.map(|a| a.text));
        }
    }
}

#[test]
fn near_misses_are_suggested_never_assumed() {
    for (q, hint) in [
        ("population of Frnace", "France"),
        ("popluation of France", "population of France"),
        ("capital of Austrlia", "Australia"),
        ("molar mass of glucoze", "glucose"),
        ("atomic number of golld", "gold"),
        ("planck constnat", "Planck constant"),
        ("mass of jupitar", "Jupiter"),
        ("distance between paris and tokio", "Tokyo"),
        ("gdp of germny", "Germany"),
        ("melting point of tungstan", "tungsten"),
        ("population of korea", "South Korea or North Korea"),
        ("gdp of congo", "Republic of the Congo"),
        ("mercury", "planet mercury"),
        ("density of mercury", "element mercury"),
        ("10 g of oxygen to moles", "O2"),
        ("population of texas", "US state"),
        ("capital of england", "United Kingdom"),
        ("population of springfield", "more than one"),
    ] {
        let e = err(q);
        assert!(e.contains(hint), "{q}: {e}");
    }
    assert!(!err("capital of Wakanda").contains("mean"));
    for q in ["population of xyzzy", "gdp of narnia", "atomic number of unobtainium", "molar mass of Xx2", "capital of the moon", "population of mars"] {
        err(q);
    }
}

#[test]
fn refuses_what_it_cannot_know() {
    assert!(err("population of India in 2050").contains("guess"));
    assert!(err("population of France in 1700").contains("starts in 1960"));
    assert!(err("distance earth to mars").contains("changes"));
    assert!(err("boiling point of water").contains("elements only"));
    assert!(err("infant mortality of kenya").contains("child mortality of Kenya"));
    assert!(err("atomic weight of technetium").contains("no standard atomic weight"));
    assert!(err("molar mass of TcO2").contains("no standard atomic weight"));
    assert!(err("element 119").contains("118"));
    assert!(err("mass of water").contains("How much"));
    assert!(ok("melting point of helium").notes.iter().any(|x| x.contains("freezes only")));
}

#[test]
fn definitions_are_exact_measurements_are_not() {
    for q in ["speed of light", "planck constant", "avogadro constant", "elementary charge", "standard gravity", "astronomical unit"] {
        let a = ok(q);
        assert_eq!(a.status, Status::Exact, "{q}");
        assert!(a.value.unwrap().show_range() == "exact", "{q}");
    }
    let g = ok("gravitational constant");
    assert_eq!(g.status, Status::Sourced);
    let v = g.value.unwrap();
    assert_eq!((v.lo, v.hi), (&n("667415") * &n("0.0000000000000001"), &n("667445") * &n("0.0000000000000001")));
    // R = N_A k, both fixed since 2019: 8.31446261815324 exactly
    let r = ok("gas constant").value.unwrap();
    assert!(r.lo <= n("8.31446261815324") && n("8.31446261815324") <= r.hi);
    assert_eq!(ok("population of france").status, Status::Sourced);
    assert_eq!(ok("molar mass of water").status, Status::Derived);
    assert_eq!(ok("distance between paris and london").status, Status::Estimate);
    // Nobody travels between a town and itself: no estimate, no margin
    let same = ok("distance between london and london");
    assert_eq!((same.status == Status::Estimate, same.text.as_str()), (false, "0 km: both are the same place"));
}

#[test]
fn every_figure_has_a_receipt() {
    for q in [
        "population of France", "area of Norway", "density of iron", "mass of the moon", "speed of light", "molar mass of NaCl", "gold", "france", "jupiter", "table salt", "top 10 countries by gdp",
        "population of london", "distance between rome and berlin", "10 g H2 + 10 g O2 -> H2O", "how many moles are in 10 g of NaCl", "percent of carbon in CO2", "unemployment in spain in 2010",
        "population of japan from 1960 to 2020", "compare gdp of india, china and brazil",
    ] {
        let a = ok(q);
        assert!(!a.receipts.is_empty(), "{q}");
        for r in &a.receipts {
            assert!(!r.source.name.is_empty() && !r.source.licence.is_empty() && r.source.url.starts_with("https://") && r.source.retrieved.starts_with("2026-"), "{q}");
            assert!(!r.value.is_empty() && !r.valid.is_empty(), "{q}: {}", r.claim);
        }
        assert!(a.reason.ends_with('.') && !a.reason.contains(". "), "{q}: {}", a.reason);
        if let Some(v) = &a.value {
            assert!(v.lo <= v.mid && v.mid <= v.hi, "{q}");
            assert!(!a.range_means.is_empty(), "{q}");
        }
        assert!(a.to_string().contains(a.status.name()));
        assert!(!a.to_string().contains("proved"));
    }
}

#[test]
fn disagreeing_sources_are_all_shown() {
    let a = ok("area of France");
    assert_eq!(a.receipts.len(), 3);
    assert!(a.text.contains("sources range from"));
    let v = a.value.unwrap();
    assert!(v.lo <= n("547030") && v.hi >= n("643801"));
    // the World Bank's 15.6 million km^2 must not lead
    assert!(ok("area of Canada").text.starts_with("9,984,670"));
    let v = ok("melting point of tungsten").value.unwrap();
    assert!(v.lo <= n("3683.15") && v.hi >= n("3695"));
}

#[test]
fn countries() {
    text("capital of South Africa", "Pretoria (executive branch), Bloemfontein (judiciary), Cape Town (legislature)");
    text("capital of vatican", "Vatican City");
    text("capital of palestine", "East Jerusalem (de jure), Ramallah (de facto)");
    text("currency of japan", "Yen (JPY)");
    text("calling code of italy", "+39");
    text("continent of kenya", "Africa");
    assert!(ok("neighbours of iceland").text.starts_with("none"));
    assert!(ok("population of Cote d'Ivoire").reading.contains("Ivory Coast"));
    assert!(ok("georgia").notes.iter().any(|x| x.contains("not the US state")));
    assert!(ok("population of france").series.len() > 60);
    let a = ok("population of japan from 1960 to 2020");
    assert_eq!((a.series[0].0, a.series.last().unwrap().0), (1960, 2020));
    text("country with highest life expectancy in africa", &ok("country in africa with the highest life expectancy").text);
    assert_eq!(ok("smallest country in the world").text, "Vatican City: 0.44 km^2");
    assert!(ok("largest country in africa").text.starts_with("Algeria"));
    assert_eq!(ok("top 7 countries by population").table.unwrap().rows.len(), 7);
    assert!(ok("largest city in france").text.starts_with("Paris"));
}

#[test]
fn elements_and_planets() {
    text("symbol for gold", "Au");
    text("electron configuration of iron", "[Ar] 3d6 4s2");
    text("electronegativity of fluorine", "3.98 (Pauling scale)");
    assert!(ok("element 79").text.contains("gold"));
    assert!(ok("which element has atomic number 26").text.contains("iron"));
    assert!(ok("mass of mercury").text.ends_with("kg"));
    assert!(ok("atomic weight of mercury").text.starts_with("200.59"));
    text("which planet is closest to the sun", "Mercury: 57.9 million km");
    assert!(ok("largest planet").text.starts_with("Jupiter"));
    text("distance from the earth to the moon", "384,400 km");
    // GM / G against the fact sheet's 7.346e22 kg
    let m = ok("mass of the moon").value.unwrap();
    assert!((m.mid.to_f64() / 7.346e22 - 1.0).abs() < 1e-4);
    // Vincenty distance Paris to London (GeoNames centres) is 343.9 km
    let d = ok("distance between paris and london").value.unwrap();
    assert!(d.lo < n("343") && n("345") < d.hi);
}

#[test]
fn formulas() {
    let f = |s: &str| parse_formula(s).unwrap_or_else(|e| panic!("{s}: {e}"));
    let count = |s: &str, z: u8| f(s).atoms.get(&z).map_or(0.0, |x| x.to_f64());
    assert_eq!(count("Ca10(PO4)6(OH)2", 8), 26.0);
    assert_eq!(count("K4[Fe(CN)6]·3H2O", 1), 6.0);
    for s in ["CuSO4.5H2O", "CuSO4·5H2O", "CuSO4*5H2O", "CuSO4 · 5 H2O", "CuSO₄·5H₂O", "CuSO4•5H2O"] {
        assert_eq!((count(s, 8), count(s, 1)), (9.0, 10.0), "{s}");
    }
    assert_eq!(count("CaSO4.0.5H2O", 1), 1.0);
    assert_eq!(count("CaSO4·0.5H2O", 8), 4.5);
    assert_eq!(count("YBa2Cu3O6.93", 8), 6.93);
    assert_eq!(count("Fe0.95O", 26), 0.95);
    assert_eq!(count("{[(CH3)2]2}2", 6), 8.0);
    for (s, q) in [
        ("SO4^2-", -2), ("SO42-", -2), ("SO4 2-", -2), ("SO4(2-)", -2), ("SO₄²⁻", -2), ("NH4+", 1), ("Fe3+", 3), ("Fe^3+", 3), ("Fe+3", 3), ("Fe+++", 3), ("Cl-", -1), ("[Fe(CN)6]4-", -4), ("MnO4-", -1),
        ("Cr2O72-", -2), ("Hg2^2+", 2), ("e-", -1), ("H+", 1), ("Na+", 1), ("H2O", 0), ("PO4^3−", -3),
    ] {
        assert_eq!(f(s).charge, q, "{s}");
    }
    assert_eq!(count("SO42-", 8), 4.0);
    for s in ["", "h2o!", "Xx", "(H2O", "H2O)", "()", "H0", "(H2O]", "O2-", "N3-", "2", "H2.3He", "Ab2", "h", "H^", "H^x", "H^2", "H+-", "H^999+", "·", "H2O·", "H99999999999999", "é", "H_2O", "H 2-- O", "1/2"] {
        assert!(parse_formula(s).is_err(), "{s}");
    }
    assert!(parse_formula(&("(".repeat(100) + "H" + &")".repeat(100))).is_err());
    assert!(parse_formula(&"((((((((((H9999)9999)9999)9999)9999)9999)9999)9999)9999)9999)".to_string()).is_err());
}

#[test]
fn equations() {
    text("KMnO4 + HCl = KCl + MnCl2 + H2O + Cl2", "2 KMnO4 + 16 HCl -> 2 KCl + 2 MnCl2 + 8 H2O + 5 Cl2");
    text("MnO4- + Fe2+ + H+ -> Mn2+ + Fe3+ + H2O", "MnO4^- + 5 Fe^2+ + 8 H^+ -> Mn^2+ + 5 Fe^3+ + 4 H2O");
    text("H+ + OH- -> H2O", "H^+ + OH^- -> H2O");
    text("Ag+ + Cl- → AgCl", "Ag^+ + Cl^- -> AgCl");
    text("Al+HCl->AlCl3+H2", "2 Al + 6 HCl -> 2 AlCl3 + 3 H2");
    text("Na(s) + H2O(l) -> NaOH(aq) + H2(g)", "2 Na + 2 H2O -> 2 NaOH + H2");
    text("methane + oxygen -> carbon dioxide + water", "CH4 + 2 O2 -> CO2 + 2 H2O");
    text("balance Fe3+ + e- -> Fe2+", "Fe^3+ + e^- -> Fe^2+");
    let a = ok("Cr2O7^2- + H2O2 + H+ -> Cr^3+ + O2 + H2O");
    assert!(a.text.starts_with("not unique: 2") && a.steps.len() == 2);
    assert!(ok("2 H2 + O2 -> 2 H2O").notes[0].contains("already balance"));
    assert!(ok("H2 + O2 -> 2 H2O").notes[0].contains("don't balance"));
    assert!(err("CO + H2 -> CO2").contains("hydrogen"));
    assert!(err("balance H2O -> H2O2").contains("No set"));
    assert!(err("balance Fe2+ -> Fe3+").contains("No set"));
    assert!(err("balance H2 + O2 + -> H2O").contains("nothing"));
    assert!(err("balance H2 + O2").contains("arrow"));
    assert!(err("balance H2O + CO2 -> H2O + C + O2").contains("both sides"));
    assert!(err("CH4 + O2 -> CO2 + H2O + Xy").contains("Xy"));
}

#[test]
fn everyday_materials_are_not_called_pure() {
    for q in ["formula of rust", "molar mass of rust", "rust", "molar mass of bleach"] {
        assert!(ok(q).notes.iter().any(|x| x.contains("main substance")), "{q}");
    }
    assert!(!ok("molar mass of water").notes.iter().any(|x| x.contains("main substance")));
}

#[test]
fn units_asked_for_are_not_quietly_ignored() {
    let note = |q: &str| ok(q).notes.join(" ");
    // exact factors: 1 mile = 1.609344 km, 1 pound = 0.45359237 kg
    assert!(note("speed of light in km/s").contains("That is 299,792.458 km/s"));
    assert!(note("speed of light in mph").contains("about 670,616,630 mph"));
    assert!(note("mass of the earth in pounds").contains("1.3166 × 10^25 pounds"));
    assert!(note("area of canada in square miles").contains("about 3,860,000 square miles"));
    assert!(note("distance from london to paris in miles").contains("about 213 miles") || note("distance from london to paris in miles").contains("about 214 miles"));
    assert!(note("density of iron in kg/m^3").contains("7874 kg/m^3"));
    assert!(note("temperature of venus in fahrenheit").contains("867.2 °F"));
    assert!(note("population of france in millions").contains("million people"));
    assert!(note("electron mass in ev").contains("isn't converted"));
    assert!(!note("mass of the earth in kg").contains("converted"));
    // 1811 K = 1537.85 C = 2800.13 F
    assert!(note("melting point of iron in fahrenheit").contains("2800.13 °F"));
    text("mass of 3 mol O2 in kg", "0.095994 kg");
}

#[test]
fn amounts() {
    // 10 / 58.44 = 0.17112
    text("how many moles are in 10 g of NaCl", "0.17112 mol");
    text("10g NaCl in moles", "0.17112 mol");
    text("mass of 2 mol of water", "36.030 g");
    let a = ok("how many molecules are in 2 moles of CO2");
    assert_eq!(a.status, Status::Exact);
    assert_eq!(a.value.unwrap().mid, &n("1204428152") * &n("1000000000000000"));
    // by hand: 10 g O2 = 0.31252 mol, twice that of H2O at 18.015
    let a = ok("10 g H2 + 10 g O2 -> H2O");
    assert_eq!(a.text, "11.260 g H2O");
    assert!(a.notes[0].starts_with("O2 runs out first"));
    text("how many grams of CO2 from 10 g of C3H8 in C3H8 + O2 -> CO2 + H2O", "29.940 g CO2");
    assert!(err("10 g He + O2 -> H2O").contains("only on"));
    assert!(err("0 g of NaCl to moles").contains("greater than zero"));
    text("percent of carbon in CO2", "27.292%");
    // each end pairs one element's low weight with the other's high one
    let v = ok("percent of carbon in CO2").value.unwrap();
    let (c0, c1, o0, o1) = (12.0096, 12.0116, 15.99903, 15.99977);
    assert!((v.lo.to_f64() - 100.0 * c0 / (c0 + 2.0 * o1)).abs() < 1e-6 && (v.hi.to_f64() - 100.0 * c1 / (c1 + 2.0 * o0)).abs() < 1e-6);
}

#[test]
fn hostile_input_never_panics() {
    let mut all: Vec<String> = ["(", "[", "+", "-", "^", ".", "·", "->", "H", "1", "é", "\u{202e}", "🜚", "₂", "⁺", " ", "of ", "population ", "0", "\0", "\u{1}", "’s", "e-"].iter().flat_map(|s| [1, 2, 3, 50, 400, 5000].map(|k| s.repeat(k))).collect();
    let bits = [
        "population", "of", "France", "in", "1990", "H2O", "+", "->", "10", "g", "mol", "molar mass", "balance", "vs", "and", "\u{1}", "’s", "top", "countries", "by", "distance", "between", "Paris", "^2-", "(", "é",
        "to", "=", "mercury", "how many", "atoms", "element", "999", "O2", "compare", ",", "area", "0", "-", "city", "largest", "limiting reagent", "percent of", "carbon", "from", "is",
    ];
    // a small multiplicative generator, so failures repeat
    let mut s: u64 = 12345;
    for _ in 0..4000 {
        let mut q = String::new();
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        for k in 0..(s >> 33) % 9 + 1 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407 + k);
            q += bits[(s >> 33) as usize % bits.len()];
            if s >> 40 & 3 != 0 {
                q.push(' ');
            }
        }
        all.push(q);
    }
    all.push(format!("balance {} -> H2O", (1..60).map(|i| format!("H{i}")).collect::<Vec<_>>().join(" + ")));
    all.push(format!("balance {} -> {}", (1..20).map(|i| format!("C{i}H{}O{}N{}", i * i, 40 - i, i % 7 + 1)).collect::<Vec<_>>().join(" + "), (1..20).map(|i| format!("C{}H{}O{}N{}S{}", 21 - i, i + 1, i * 3, i % 5 + 1, i)).collect::<Vec<_>>().join(" + ")));
    all.push(format!("balance {} -> {}", (1..19).map(|i| format!("C{i}H{}O{}", i * i % 23 + 1, (40 - i) % 11 + 1)).collect::<Vec<_>>().join(" + "), (1..19).map(|i| format!("C{}H{}O{}", 21 - i, i * 7 % 19 + 1, i * 3 % 13 + 1)).collect::<Vec<_>>().join(" + ")));
    for q in &all {
        let t = quod_num::Busy::start();
        if let Some(Ok(a)) = ask(q) {
            let _ = a.to_string();
        }
        let _ = (parse_formula(q), balance(q), constant(q), element(q), country(q), substance(q));
        assert!(t.took().as_secs() < 10, "{:?} for {:.80}", t.took(), q);
    }
}

#[test]
fn credits_name_every_source() {
    let l = include_str!("../data/DATA-LICENSES.md");
    for s in sources() {
        assert!(s.id == "quod" || l.contains(s.url), "{}", s.id);
    }
    assert!(packed_size()[0] < 70_000 && packed_size()[1] < 400_000);
}

// ---------------------------------------------------------------- found by an adversarial pass

fn none(q: &str) {
    assert!(ask(q).is_none(), "{q}: {:?}", ask(q).map(|r| r.map(|a| a.text)));
}
fn starts(q: &str, t: &str) {
    assert!(ok(q).text.starts_with(t), "{q}: {}", ok(q).text);
}

/// CO is not cobalt, HF not hafnium, NO not nobelium, and so on.
#[test]
fn compounds_that_look_like_symbols() {
    text("molar mass of CO", "28.010 g/mol");
    text("molar mass of NO", "30.006 g/mol");
    text("molar mass of HF", "20.0064 g/mol");
    text("molar mass of CN", "26.018 g/mol");
    text("molar mass of Co", "58.933194 g/mol");
    text("molar mass of Hf", "178.49 g/mol");
    assert!(err("molar mass of co").contains("CO or Co"));
    assert!(err("molar mass of hf").contains("HF or Hf"));
    assert!(err("mass of 3 mol of co").contains("CO or Co"));
    text("mass of 3 mol of CO", "84.030 g");
    text("atomic number of co", "27");
    assert!(err("atomic number of CO").contains("don't know"));
    for (q, z) in [("In", "49"), ("At", "85"), ("Be", "4"), ("As", "33"), ("I", "53")] {
        text(&format!("atomic number of {q}"), z);
    }
}

#[test]
fn isotopes_are_not_counts_or_charges() {
    for q in ["molar mass of 235U", "molar mass of 13C", "molar mass of 13CO2", "molar mass of 2H2O"] {
        assert!(err(q).contains("can't start with a number"), "{q}");
    }
    for q in ["molar mass of C-14", "molar mass of U-235", "molar mass of H-1", "atomic mass of iron-56", "atomic weight of carbon-12"] {
        assert!(err(q).contains("isotope"), "{q}");
    }
    assert!(parse_formula("C-14").unwrap_err().contains("carbon-14"));
    assert_eq!(parse_formula("O-2").unwrap().charge, -2);
    assert_eq!(parse_formula("SO4-2").unwrap().charge, -2);
    assert!(parse_formula("H^2+").unwrap_err().contains("only 1"));
    assert!(parse_formula("C^40-").is_err());
    // double salts and cements do start with a number
    text("molar mass of 2CaSO4·H2O", "290.28 g/mol");
}

/// Every word of a ranking question counts: these used to answer a simpler question.
#[test]
fn rankings_drop_no_words() {
    // World Bank figures for those years
    text("top 5 countries by gdp in 2000", "United States, Japan, Germany, United Kingdom, France");
    starts("largest country by population in 1960", "China: 667,070,000");
    starts("second largest country", "Canada");
    starts("2nd largest city in france", "Marseille");
    starts("third most populous country", "United States");
    text("top 3 european countries by population", "Russia, Germany, United Kingdom");
    starts("largest city in africa", "Kinshasa");
    starts("least populated country", "Vatican City");
    assert_eq!(ok("top 3 countries by population in 2020").valid, "2020");
    for (q, w) in [("top 5 countries in the eu by gdp", "eu"), ("largest dwarf planet", "dwarf"), ("top 5 latin american countries by gdp", "latin"), ("largest city in texas", "texas")] {
        assert!(err(q).contains(&format!("'{w}'")), "{q}");
    }
    for q in ["top 0 countries by gdp", "top -5 countries by gdp", "top 2.5 countries by gdp", "top 9999999 countries by gdp"] {
        err(q);
    }
    assert!(err("most populous country in 1800").contains("no figures"));
    assert!(err("largest country in 1960").contains("year-by-year"));
    assert!(err("tenth largest planet").contains("Only 8"));
    // not sorted by a figure the data doesn't have
    err("country with the highest co2 emissions");
    // helium has no electronegativity on Pauling's scale
    text("top 3 elements by electronegativity", "fluorine, oxygen, chlorine");
    // territories only when asked for
    assert!(ok("smallest countries and territories by population").text.contains("Pitcairn"));
}

#[test]
fn the_figure_that_leads_is_the_better_one() {
    starts("boiling point of aluminium", "2792 K");
    starts("boiling point of silicon", "3538 K");
    starts("melting point of tungsten", "3695 K");
    starts("electronegativity of sodium", "0.93");
    assert!(err("electronegativity of helium").contains("no figure"));
    // the other source is still shown
    assert!(ok("boiling point of aluminium").text.contains("2600.15 K"));
    text("atomic weight of lead", "207.2");
    text("atomic weight of hydrogen", "1.0080");
}

#[test]
fn facts_that_changed_or_are_disputed() {
    text("currency of bulgaria", "Euro (EUR)");
    assert!(ok("exchange rate of bulgaria").text.ends_with("BGN per US$"));
    assert!(err("exchange rate of turkmenistan").contains("no exchange rate"));
    assert!(err("official language of brazil").contains("which are official"));
    assert!(ok("capital of israel").notes[0].contains("Disputed"));
    assert!(!ok("neighbours of albania").text.contains("Serbia"));
    assert!(ok("neighbours of cuba").text.starts_with("none"));
    assert!(ok("neighbours of botswana").text.contains("Zambia"));
    // borders go both ways
    for c in all_countries() {
        for n in &c.neighbours {
            assert!(all_countries().iter().find(|x| x.iso2 == *n).unwrap().neighbours.contains(&c.iso2), "{} {n}", c.iso2);
        }
    }
}

#[test]
fn comparisons_say_what_they_can() {
    assert_eq!(ok("compare population of paris and london").status, Status::Estimate);
    // 464 °C is not "31 times" 15 °C
    assert!(!ok("compare temperature of venus and earth").text.contains("times"));
    starts("compare moons of mars and earth", "Mars has 2 times the number of moons");
}

#[test]
fn balances_are_counted_as_the_null_space_has_them() {
    // 7 substances, 3 elements: 4 dimensions, but the solution cone can have more edges
    let b = balance("C + O2 + H2 -> CO + CO2 + H2O + CH4").unwrap();
    assert_eq!(b.dimension(), 4);
    // 9 substances, 3 elements: dimension 6 and more than 6 edges (dimension checked with SymPy)
    let b = balance("CO + O2 + H2 + CH4 -> CO2 + H2O + C2H6 + CH3OH + C2H5OH").unwrap();
    assert_eq!(b.dimension(), 6);
    assert!(b.independent.len() > 6);
    assert!(ok("balance CO + O2 + H2 + CH4 -> CO2 + H2O + C2H6 + CH3OH + C2H5OH").text.starts_with("not unique: 6 independent"));
    text("balance CH4 + 2O2 -> CO2 + 2H2O + 890 kJ", "CH4 + 2 O2 -> CO2 + 2 H2O");
    for q in ["balance the equation x^2 = 4", "balance x + y -> z", "balance 2x = 4"] {
        none(q);
    }
}

#[test]
fn the_amount_asked_for_is_the_one_given() {
    // 5 mol O2 per mol C3H8: 10/44.097*5*31.998 = 36.28
    text("how many grams of O2 are needed for 10 g of C3H8 in C3H8 + O2 -> CO2 + H2O", "36.281 g O2");
    text("how many moles of H2O from 2 mol H2 in 2 H2 + O2 -> 2 H2O", "2 mol H2O");
    text("10 g NaCl -> moles", "0.17112 mol");
    text("limiting reagent of 10 g H2 and 10 g O2 -> H2O", "11.260 g H2O");
    let a = ok("percent of carbon in C60");
    assert!(a.status == Status::Exact && a.text.starts_with("100%"), "{}", a.text);
}

#[test]
fn numbers_and_names_are_read_whole() {
    for q in ["element 7.9", "element -5", "population of france in 19.90"] {
        assert!(!matches!(ask(q), Some(Ok(_))), "{q}");
    }
    starts("population of odessa", "907,000");
    starts("population of nyc", "8,804,190");
    starts("population of izmir", "2,938,292");
    text("gdp of france per capita", &ok("gdp per capita of france").text);
    assert!(err("population of africa").contains("region"));
    assert!(err("capital of germany in 1980").contains("year-by-year"));
    assert!(err("molar mass of steel").contains("don't know a formula or substance"));
    ok("could you tell me the population of france");
    ok("sun");
    ok("distance from Kinshasa, Democratic Republic of the Congo to Kyiv, Ukraine");
}

#[test]
fn parts_and_sums_are_not_quietly_dropped() {
    assert!(err("total population of france and germany").contains("not work out a total"));
    assert!(err("average population of france and germany").contains("average"));
    // The far better known one of a name is taken and the others are named; where none is, the question comes back
    starts("population of barcelona", "1,686,208");
    assert!(ok("population of barcelona").notes.iter().any(|n| n.contains("Barcelona, Venezuela")));
    assert!(ok("population of toledo").reading.contains("Spain") && ok("population of london, canada").reading.contains("Canada"));
    assert!(err("population of springfield").contains("Add the state") && ok("population of springfield, illinois").reading.contains("Illinois"));
    // Smaller towns are in a table of their own, and a state is no town
    starts("population of chamonix", "10,614");
    assert!(ok("distance from chamonix to geneva").reading.contains("Chamonix-Mont-Blanc"));
    assert!(err("population of florida").contains("US state"));
    assert!(err("smallest city in france").contains("100,000"));
    assert!(err("population of france excluding paris").contains("don't know"));
    // 1.0080 u in kg, 1.0080 * 1.66053906892e-27
    let v = ok("mass of a hydrogen atom").value.unwrap();
    assert_eq!(v.unit, "kg");
    assert!((v.mid.to_f64() / 1.673823381e-27 - 1.0).abs() < 1e-8);
    text("orbital period of the earth around the sun", &ok("orbital period of the earth").text);
    text("density of oxygen gas", &ok("density of oxygen").text);
    for q in ["half the mass of the earth", "mass of 2 earths", "speed of light in glass", "radius of the earth's core", "core temperature of the sun", "boiling point of iron at 2 atm", "largest moon of jupiter"] {
        assert!(!matches!(ask(q), Some(Ok(_))), "{q}");
    }
}
