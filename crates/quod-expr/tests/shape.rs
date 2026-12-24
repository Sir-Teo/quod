//! Promises of the expression type that other crates and old files rely on.
use quod_expr::{cmp, parse, sym, wire, Data, Expr, Leaf, Node, Source, Sym};
use std::cmp::Ordering;
use std::sync::Arc;

struct Quantity {
    amount: f64,
    unit: &'static str,
    from: [Arc<Source>; 1],
}
impl Leaf for Quantity {
    fn to_expr(&self) -> Expr {
        Expr::call("Quantity", vec![Expr::real(self.amount), Expr::str(self.unit)])
    }
    fn sources(&self) -> &[Arc<Source>] {
        &self.from
    }
}
fn quantity() -> Expr {
    Expr::leaf(Quantity { amount: 9.80665, unit: "m/s^2", from: [Source::new("CGPM 1901", "standard gravity").into()] })
}
#[test]
fn small_and_sendable() {
    assert_eq!(std::mem::size_of::<Expr>(), 16);
    fn ok<T: Send + Sync + 'static>() {}
    ok::<Expr>();
}
/// If this stops compiling, someone added an eighth shape and broke every crate and every file.
#[test]
fn seven_shapes_for_good() {
    let name = |e: &Expr| match e.node() {
        Node::Int(_) => "int",
        Node::Rat(_) => "rat",
        Node::Real(_) => "real",
        Node::Dec(..) => "dec",
        Node::Str(_) => "str",
        Node::Sym(_) => "sym",
        Node::Fn(..) => "fn",
    };
    assert_eq!(name(&quantity()), "fn");
    assert_eq!(name(&Expr::ints(vec![1, 2])), "fn");
}
#[test]
fn a_leaf_is_what_it_stands_for() {
    let (q, plain) = (quantity(), quantity().as_leaf::<Quantity>().unwrap().to_expr());
    assert_eq!(q, plain);
    assert_eq!(plain, q);
    assert_eq!(q.stable_hash(), plain.stable_hash());
    assert_eq!(cmp(&q, &plain), std::cmp::Ordering::Equal);
    assert_eq!(q.to_string(), plain.to_string());
    assert_eq!(q.head_name(), Some("Quantity"));
    assert_eq!(q.leaf_dyn().unwrap().sources()[0].name, "CGPM 1901");
    let f = Expr::call("f", vec![q.clone(), Expr::sym("x")]);
    assert_eq!(f, wire::decode(&wire::encode(&f)).unwrap());
    // Rewriting next to a leaf keeps the leaf.
    let g = f.subst_raw(&Expr::sym("x"), &Expr::from(1));
    assert!(g.args()[0].as_leaf::<Quantity>().is_some());
}
#[test]
fn storage_does_not_show() {
    let p = Expr::packed(vec![2, 2], Data::I64(vec![1, 2, 3, 4]));
    let l = parse("{{1,2},{3,4}}").unwrap();
    assert_eq!((&p, p.stable_hash()), (&l, l.stable_hash()));
    let x = Expr::packed(vec![2], Data::Exact(vec![quod_num::Rat::frac(1, 2), 3.into()]));
    assert_eq!(x, Expr::list(vec![Expr::frac(1, 2), Expr::from(3)]));
    for e in [p, x, Expr::reals(vec![0.1, -0.0]), Expr::association([(Expr::str("a"), Expr::from(1))]), Expr::symbol(Sym::new("t").temporary(7))] {
        assert_eq!(wire::decode(&wire::encode(&e)).unwrap(), e);
    }
}
#[test]
fn locals_are_marked() {
    let e = Expr::fn2(sym::PLUS, Expr::local(0), Expr::from(1));
    assert!(e.has_local() && e.bloom() == 0 && Sym::local(3).as_local() == Some(3));
    assert!(!Expr::symbol(Sym::new("x").temporary(1)).has_local());
}
#[test]
fn deep_and_shared() {
    let mut e = Expr::sym("x");
    for _ in 0..200_000 {
        e = Expr::call("f", vec![e]);
    }
    let b = wire::encode(&e);
    assert_eq!(wire::decode(&b).unwrap(), e);
    let mut d = Expr::sym("x");
    for _ in 0..200 {
        d = Expr::fn2(sym::PLUS, d.clone(), d);
    }
    assert!(wire::encode(&d).len() < 2000 && d.size() == u64::MAX);
    assert_eq!(wire::from_link(&wire::to_link(&d)).unwrap(), d);
}
#[test]
fn damage_is_noticed() {
    let b = wire::encode(&parse("f[x, 2.5, \"text\", 123456789012345678901234567890]").unwrap());
    for i in 0..b.len() {
        for bit in 0..8 {
            let mut c = b.clone();
            c[i] ^= 1 << bit;
            assert!(wire::decode(&c).is_err());
        }
        assert!(wire::decode(&b[..i]).is_err());
    }
}
/// Written by version 1. These bytes must be readable forever; never edit them.
#[test]
fn frozen_v1() {
    let want = Expr::call("f", vec![Expr::sym("x"), Expr::from(-3), Expr::frac(22, 7), Expr::real(0.5), Expr::str("é"), Expr::ints(vec![1, 300])]);
    let hex = include_str!("wire_v1.hex").trim();
    let b: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    let now: String = wire::encode(&want).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(now, hex);
    assert_eq!(wire::decode(&b).unwrap(), want);
}
#[test]
fn frozen_v2() {
    let want = Expr::call("Image", vec![Expr::packed(vec![2, 3], Data::U8(vec![0, 1, 2, 127, 128, 255])), Expr::packed(vec![3], Data::F32(vec![0.5, -1.25, 0.1]))]);
    let hex = include_str!("wire_v2.hex").trim();
    let b: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    let now: String = wire::encode(&want).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(now, hex);
    assert_eq!(wire::decode(&b).unwrap(), want);
    // Short numbers are the same values as long ones, and say so in every comparison.
    let long = Expr::call("Image", vec![quod_expr::parse("{{0,1,2},{127,128,255}}").unwrap(), Expr::reals(vec![0.5, -1.25, 0.1f32 as f64])]);
    assert_eq!((want.clone(), want.stable_hash()), (long.clone(), long.stable_hash()));
    // A file that says it is of version 1 has no such arrays.
    let mut old = b.clone();
    old[2] = 1;
    assert!(wire::decode(&old).is_err());
    assert_eq!(wire::encode(&long)[2], 1, "what version 1 can say is still written so that it can be read there");
    assert!(wire::decode(&b[..b.len() - 9]).is_err());
}
/// The same value in every storage form is one value, also deep inside other expressions, where size and hash are cached.
#[test]
fn storage_does_not_show_inside() {
    let rat = |a, b| quod_num::Rat::frac(a, b);
    let pairs = [
        (Expr::packed(vec![2, 2], Data::I64(vec![1, 2, 3, 4])), "{{1,2},{3,4}}"),
        (Expr::packed(vec![2, 1, 2], Data::I64(vec![1, 2, 3, 4])), "{{{1,2}},{{3,4}}}"),
        (Expr::packed(vec![3], Data::Exact(vec![rat(1, 2), rat(3, 1), rat(-2, 3)])), "{1/2, 3, -2/3}"),
        (Expr::packed(vec![0, 3], Data::I64(vec![])), "{}"),
        (Expr::packed(vec![2, 0], Data::F64(vec![])), "{{},{}}"),
        (Expr::packed(vec![1], Data::C64(vec![[1.5, 2.5]])), "{Complex[1.5, 2.5]}"),
        (Expr::packed(vec![2, 2], Data::U8(vec![1, 2, 3, 255])), "{{1,2},{3,255}}"),
        (Expr::packed(vec![2], Data::F32(vec![0.5, -0.0])), "{0.5, 0.}"),
        (Expr::association([(Expr::from(1), Expr::frac(1, 2)), (Expr::from(2), Expr::list(vec![]))]), "Association[1 -> 1/2, 2 -> {}]"),
        (Expr::association([]), "Association[]"),
    ];
    // Take the parsed text apart and build it from plain calls, so that nothing is packed or already equal by address.
    fn plain(e: &Expr) -> Expr {
        match e.node() {
            Node::Fn(h, a) => {
                let a: Vec<Expr> = a.iter().map(plain).collect();
                match (h.as_sym(), &a[..]) {
                    (Some(sym::TIMES), [x, y]) => Expr::rat(&x.as_rat().unwrap() * &y.as_rat().unwrap()),
                    (Some(sym::POWER), [x, _]) => Expr::rat(x.as_rat().unwrap().recip()),
                    _ => Expr::apply(plain(h), a),
                }
            }
            _ => e.clone(),
        }
    }
    for (e, text) in pairs {
        let p = plain(&parse(text).unwrap());
        assert_eq!(e.flags() | p.flags(), e.flags(), "flags may overstate, never understate: {text}");
        for (x, y) in [(&e, &p), (&p, &e)] {
            assert_eq!((x, x.size(), x.depth(), x.stable_hash()), (y, y.size(), y.depth(), y.stable_hash()), "{text}");
            let f = |z: &Expr| Expr::call("f", vec![Expr::sym("u"), z.clone(), Expr::call("g", vec![z.clone()])]);
            assert_eq!((f(x), f(x).stable_hash()), (f(y), f(y).stable_hash()), "{text}");
            assert_eq!(cmp(&f(x), &f(y)), std::cmp::Ordering::Equal);
            assert!(f(x).contains(y) && f(x).subst_raw(y, &Expr::from(7)) == f(&Expr::from(7)));
        }
        assert_eq!(wire::decode(&wire::encode(&e)).unwrap(), p);
    }
}
#[test]
fn substitution_takes_the_largest_part_once() {
    let s = |e: &str, a: &str, b: &str| parse(e).unwrap().subst_raw(&parse(a).unwrap(), &parse(b).unwrap()).to_string();
    assert_eq!(s("f[f[x]]", "f[x]", "x"), "f[x]");
    assert_eq!(s("f[f[x], x]", "x", "f[x]"), "f[f[f[x]], f[x]]");
    assert_eq!(s("f[x][f]", "f", "g"), "g[x][g]");
    let mut e = Expr::sym("x");
    for _ in 0..100_000 {
        e = Expr::call("f", vec![e]);
    }
    let r = e.subst_raw(&Expr::sym("x"), &Expr::call("f", vec![Expr::sym("y")]));
    assert_eq!((r.depth(), r.contains(&Expr::sym("x"))), (100_001, false));
    assert_eq!(e.subst_raw(&Expr::call("f", vec![Expr::sym("x")]), &Expr::sym("x")).depth(), 99_999);
}
#[test]
fn order_is_an_order() {
    use std::cmp::Ordering::*;
    let c = |a: &str, b: &str| {
        let (a, b) = (parse(a).unwrap(), parse(b).unwrap());
        assert_eq!(cmp(&a, &b), cmp(&b, &a).reverse());
        assert_eq!(cmp(&a, &b) == Equal, a == b);
        cmp(&a, &b)
    };
    assert_eq!(c("Times[a]", "Times[b]"), Less);
    assert_eq!(c("Times[a]", "Times[a]"), Equal);
    assert_eq!((c("x", "x^2"), c("x^2", "y"), c("y", "x y")), (Less, Less, Less));
    assert_eq!((c("0.5", "1"), c("1", "a"), c("\"z\"", "a"), c("a", "f[a]")), (Less, Less, Less, Less));
    assert_eq!((c("a", "B"), c("b", "B")), (Less, Less));
}
#[test]
fn changing_an_element_keeps_the_facts() {
    let mut e = Expr::list((0..5).map(|k| Expr::call("h", vec![Expr::from(k)])).collect());
    let old = e.clone();
    assert!(e.set_at(2, Expr::frac(1, 2)) && !e.set_at(5, Expr::null()));
    let want = parse("{h[0], h[1], z, h[3], h[4]}").unwrap().subst_raw(&Expr::sym("z"), &Expr::frac(1, 2));
    assert_eq!((&e, e.size(), e.stable_hash()), (&want, want.size(), want.stable_hash()));
    assert_eq!(old.at(2), Some(parse("h[2]").unwrap()));
    // An element so large that its size does not fit
    let mut d = Expr::sym("x");
    for _ in 0..70 {
        d = Expr::fn2(sym::PLUS, d.clone(), d);
    }
    let mut e = Expr::call("f", vec![d, Expr::sym("y")]);
    e.set_at(0, Expr::from(1));
    assert_eq!(e, parse("f[1, y]").unwrap());
    let mut p = Expr::ints(vec![1, 2, 3]);
    p.set_at(1, Expr::sym("x"));
    assert_eq!(p, parse("{1, x, 3}").unwrap());
}
/// Leaves are turned into ordinary expressions while saving. Those must not be mistaken for each other when memory is reused.
#[test]
fn many_leaves_are_saved_apart() {
    let q = |k: usize| Expr::leaf(Quantity { amount: (k % 7) as f64, unit: if k % 3 == 0 { "m" } else { "s" }, from: [Source::new("test", "").into()] });
    let e = Expr::list((0..500).map(q).collect());
    assert_eq!(wire::decode(&wire::encode(&e)).unwrap(), e);
}
#[test]
fn a_file_cannot_name_a_slot() {
    let b = wire::encode(&Expr::fn2(sym::PLUS, Expr::local(0), Expr::from(1)));
    assert!(wire::decode(&b).is_err());
}
#[test]
fn deep_values_of_every_kind_can_be_dropped_and_compared() {
    let build = || {
        let mut e = Expr::sym("x");
        for k in 0..60_000 {
            e = if k % 2 == 0 { Expr::association([(Expr::from(1), e)]) } else { Expr::call("f", vec![e]) };
        }
        e
    };
    let (a, b) = (build(), build());
    assert!(a == b && a.stable_hash() == b.stable_hash() && a.depth() == 90_000);
    let mut c = Expr::sym("x");
    for _ in 0..60_000 {
        c = Expr::association([(Expr::from(1), c)]);
    }
    assert!(c != a);
}
#[test]
fn printing_deep_expressions() {
    // Ordinary notation for everything people will see, and text that can be read back for the rest.
    let mut e = Expr::sym("x");
    for _ in 0..500 {
        e = Expr::fn2(sym::PLUS, Expr::from(1), Expr::fn2(sym::POWER, e, Expr::from(-1)));
    }
    assert!(e.to_string().starts_with("1 + 1/(1 + 1/(1 + "));
    for _ in 0..50_000 {
        e = Expr::call("f", vec![e]);
    }
    assert!(e.to_string().starts_with("f[f[f["));
}
#[test]
fn ordering_does_not_depend_on_the_native_stack() {
    let nest = |s: &str, n: usize, both: bool| {
        let mut e = Expr::sym(s);
        for _ in 0..n {
            e = Expr::call("g", vec![e.clone(), if both { e } else { Expr::from(1) }]);
        }
        e
    };
    let (x, y) = (nest("x", 100_000, false), nest("y", 100_000, false));
    assert_eq!(quod_expr::cmp(&x, &nest("x", 100_000, false)), Ordering::Equal);
    assert_eq!(quod_expr::cmp(&x, &y), quod_expr::cmp(&y, &x).reverse());
    assert_ne!(quod_expr::cmp(&x, &y), Ordering::Equal);
    assert_eq!(quod_expr::cmp(&Expr::sym("z"), &x), Ordering::Less);
    // 2^100 leaves when written out.
    assert_eq!(quod_expr::cmp(&nest("x", 100, true), &nest("x", 100, true)), Ordering::Equal);
}
#[test]
fn infinities_are_seen_from_outside() {
    use quod_expr::flag::INFINITE;
    for (t, yes) in [("f[1, {Infinity}]", true), ("ComplexInfinity", true), ("Indeterminate + x", true), ("f[x, Pi]", false)] {
        assert_eq!(parse(t).unwrap().flags() & INFINITE != 0, yes, "{t}");
    }
    assert!(parse("f[1, {Infinity}]").unwrap().contains(&Expr::sym("Infinity")));
}
/// Many copies of every part on both sides, each used in two places: comparing every copy with every copy takes minutes.
#[test]
fn copies_are_compared_once() {
    let build = |step: usize, first: &str| {
        let n = 300;
        let mut row: Vec<Expr> = (0..n).map(|k| Expr::call("g", vec![Expr::sym(if k == 0 { first } else { "x" })])).collect();
        for _ in 0..60 {
            row = (0..n).map(|k| Expr::fn2(sym::PLUS, row[k].clone(), row[(k + step) % n].clone())).collect();
        }
        row[0].clone()
    };
    let (a, b) = (build(1, "x"), build(7, "x"));
    let (same, stopped) = quod_num::work::limited(1_000_000, || a == b);
    assert!(same && stopped.is_none(), "it took more than a million steps");
    assert!(a != build(7, "y"));
}
