//! Rooms, walls and holes: how much of a thing is needed. What is lost by cutting is an assumption with a name, and is said.
use crate::read::*;
use crate::shop::{done, money, price, round, Whole};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

fn int(n: i64) -> Rat {
    Rat::from(n)
}
const CUTTING: &str = "for cutting and breakage";
const SPILLING: &str = "for what is spilt and for uneven ground";
/// What is added for something that is lost, from 0 to 1.
fn waste(cx: &mut Cx, e: &Expr, why: &'static str) -> R<Rat> {
    match e.as_rat() {
        Some(w) if !w.is_neg() && w <= int(1) => {
            let p = percent(e);
            cx.note(if w.is_zero() { say!("Nothing is added {why}", why) } else { say!("With {p} more {why}. That is an assumption: change it with Waste, or write with 15% waste", p, why) });
            Ok(&w + &int(1))
        }
        _ => cx.refuse(No::Input, "The part for waste is a number from 0 to 1, such as 1/10 for 10 %"),
    }
}
/// Square metres of an area, or of length and width.
fn square(cx: &Cx, e: &Expr) -> R<Rat> {
    if is_flat(e) { let s = metres(cx, e)?; Ok(&s[0] * &s[1]) } else { number(cx, e, "m^2") }
}
/// The one of its parts that says in which units the question is.
fn like(e: &Expr) -> &Expr {
    if e.args_of("List").is_some() { &e.args()[0] } else { e }
}
fn cubic(cx: &Cx, e: &Expr) -> R<Rat> {
    match e.args() { [a, d] => Ok(&number(cx, a, "m^2")? * &number(cx, d, "m")?), _ => { let s = metres(cx, e)?; Ok(&(&s[0] * &s[1]) * &s[2]) } }
}
fn metres(cx: &Cx, e: &Expr) -> R<Vec<Rat>> {
    e.args().iter().map(|x| number(cx, x, "m")).collect()
}
/// An area in the unit that goes with the lengths of the question.
fn area(cx: &Cx, m2: &Rat, like: &Expr) -> R<Expr> {
    let u = if imperial(like) { "ft^2" } else { "m^2" };
    Ok(rat(round(&number(cx, &rat(m2.clone(), "m^2"), u)?, 2), u))
}
fn count(cx: &Cx, n: &Rat) -> R<i64> {
    match n.ceil_rat().to_i64().filter(|n| *n < 1_000_000_000) { Some(n) => Ok(n), None => cx.refuse(No::Input, "These are more than a billion pieces. Look at the units again") }
}
fn paint(cx: &mut Cx, m2: &Rat, coats: &Expr, coverage: &Expr, like: &Expr) -> R<Expr> {
    let Some(n) = coats.as_i64().filter(|n| (1..=20).contains(n)) else { return cx.refuse(No::Input, "The number of coats is a whole number from 1 to 20") };
    let l = &(m2 * &int(n)) / &number(cx, coverage, "m^2/L")?;
    let u = if imperial(like) { "gal" } else { "L" };
    cx.note(say!("{n} coats, and one litre covers {c} m\u{b2} once ({g} square feet from a US gallon). Both are assumptions: the tin says what its paint covers, and rough or fresh walls take more", n, c = Expr::rat(round(&number(cx, coverage, "m^2/L")?, 1)), g = Expr::rat(round(&number(cx, coverage, "ft^2/gal")?, 0))));
    Ok(rat(round(&number(cx, &rat(l, "L"), u)?, 2), u))
}
pub fn paint_area(cx: &mut Cx, a: &[Expr]) -> R {
    let m2 = square(cx, &a[0])?;
    let v = paint(cx, &m2, &a[1], &a[2], like(&a[0]))?;
    done(v)
}
pub fn paint_room(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, h) = (metres(cx, &a[0])?, number(cx, &a[1], "m")?);
    let walls = &(&(&s[0] + &s[1]) * &int(2)) * &h;
    let open = match a[4].args_of("Quantity") { Some(_) => number(cx, &a[4], "m^2")?, _ => cx.refuse(No::Input, "Doors and windows are an area, such as 3 m^2")? };
    if open >= walls {
        return cx.refuse(No::Input, "The doors and windows are as large as the walls. Look at the figures again");
    }
    let top = match a[5].is_sym("True") { true => &s[0] * &s[1], false => int(0) };
    let m2 = &(&walls - &open) + &top;
    let v = paint(cx, &m2, &a[2], &a[3], &a[0].args()[1])?;
    let mut out = vec![rule("paint", v), rule("walls", area(cx, &walls, &a[0].args()[1])?)];
    if !top.is_zero() { out.push(rule("ceiling", area(cx, &top, &a[0].args()[1])?)) }
    if !open.is_zero() { out.push(rule("doors and windows", area(cx, &open, &a[0].args()[1])?)) }
    cx.note(if open.is_zero() { "Doors and windows are not taken off, which leaves a little to spare: a door is about 2 m\u{b2}, a window 1 to 2 m\u{b2}. Write minus 4 m^2 for them" } else { "Doors and windows are taken off" });
    cx.note(if top.is_zero() { "Only the walls. Write walls and ceiling for both" } else { "The four walls and the ceiling" });
    done(list(out))
}

pub fn paint_all(cx: &mut Cx, a: &[Expr]) -> R {
    let zero = rat(int(0), "m^2");
    paint_room(cx, &[a[0].clone(), a[1].clone(), a[2].clone(), a[3].clone(), zero, Expr::sym("True")])
}
/// A room whose height was not said: the walls need it, so a usual one is taken and named.
pub fn paint_usual(cx: &mut Cx, a: &[Expr]) -> R {
    let floor = if is_flat(&a[0]) { a[0].clone() } else {
        // Of all rooms with this floor the square one has the least wall
        let m2 = square(cx, &a[0])?;
        let Some(side) = Rat::from_f64((m2.to_f64().sqrt() * 1000.0).round() / 1000.0).filter(|s| !s.is_zero()) else { return cx.refuse(No::Input, "This floor is too small") };
        cx.note(say!("A square room is assumed, {s} on each side; a long one has more wall. Write length and width for a closer figure", s = rat(round(&side, 2), "m")));
        list(vec![rat(side.clone(), "m"), rat(side, "m")])
    };
    let h = if imperial(like(&a[0])) { rat(int(8), "ft") } else { rat(Rat::frac(5, 2), "m") };
    cx.note(say!("The walls are taken to be {h} high, because their height was not said. Write it behind the room: 2.7 m high", h));
    paint_room(cx, &[floor, h, a[1].clone(), a[2].clone(), rat(int(0), "m^2"), Expr::sym("False")])
}
/// Length times width, in both worlds.
pub fn floor_area(cx: &mut Cx, a: &[Expr]) -> R {
    let m2 = square(cx, &a[0])?;
    let feet = round(&number(cx, &rat(m2.clone(), "m^2"), "ft^2")?, 2);
    cx.note("Length times width, rounded to hundredths");
    done(list(vec![rule("in square metres", rat(round(&m2, 2), "m^2")), rule("in square feet", rat(feet, "ft^2"))]))
}
/// What a ground costs at so much for a square metre.
pub fn ground_cost(cx: &mut Cx, a: &[Expr]) -> R {
    let m2 = square(cx, &a[0])?;
    let (p, coin) = price(cx, &a[1], "m^2")?;
    cx.note("Only what is asked: nothing is added for cutting, delivery or work");
    let e = money(cx, &(&m2 * &p), &coin);
    done(e)
}

// ---------- tiles, floors, carpet, wallpaper ----------

pub fn tiles(cx: &mut Cx, a: &[Expr]) -> R {
    let t = metres(cx, &a[1])?;
    let m2 = square(cx, &a[0])?;
    let one = &t[0] * &t[1];
    if one > m2 { return cx.refuse(No::Input, "One of these tiles is larger than the whole floor. Write the floor first, as in \"tiles for 4 m x 3 m with 20 cm x 20 cm tiles\"") }
    let bare = count(cx, &(&m2 / &one))?;
    let all = &(&m2 / &one) * &waste(cx, &a[2], CUTTING)?;
    let n = count(cx, &all)?;
    cx.note("Counted by area: a joint of some millimetres makes it one tile in a hundred less, and many cuts along the edges make it more");
    let area = rule("area", area(cx, &m2, like(&a[0]))?);
    // Who names no waste is told what fits, and what is commonly added stands beside it
    if n == bare {
        let more = count(cx, &(&(&m2 / &one) * &(&int(1) + &Rat::frac(1, 10))))?;
        return done(list(vec![rule("tiles", Expr::from(bare)), rule("with 10 % more for cutting", Expr::from(more)), area]));
    }
    done(list(vec![rule("tiles", Expr::from(n)), rule("without waste", Expr::from(bare)), area]))
}
/// The tiles as they lie on a floor, from the corner: whole ones, and cut ones in another colour.
pub fn tile_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, t) = (metres(cx, &a[0])?, metres(cx, &a[1])?);
    let [w, h, x, y] = [&s[0], &s[1], &t[0], &t[1]].map(|r| r.to_f64());
    let whole = |a: &Rat, b: &Rat| (a / b).floor_rat().to_i64().unwrap_or(0);
    let (nx, ny) = (count(cx, &(&s[0] / &t[0]))?, count(cx, &(&s[1] / &t[1]))?);
    if nx * ny > 2500 {
        return cx.refuse(No::Unsupported, "These are more tiles than a picture can show. Take a part of the floor");
    }
    cx.spend(200 * (nx * ny) as u64)?;
    let m = 0.08 * w.max(h);
    let mut p = Picture::new([-m, w + m], [-1.6 * m, h + m]);
    for i in 0..nx {
        for j in 0..ny {
            let (x0, y0, x1, y1) = (i as f64 * x, j as f64 * y, ((i + 1) as f64 * x).min(w), ((j + 1) as f64 * y).min(h));
            let g = 0.02 * x.min(y);
            let cut = i >= whole(&s[0], &t[0]) || j >= whole(&s[1], &t[1]);
            p = p.area([[x0 + g, y0 + g], [x1 - g, y0 + g], [x1 - g, y1 - g], [x0 + g, y1 - g]], if cut { "series2" } else { "series1" });
        }
    }
    let (full, all) = (whole(&s[0], &t[0]) * whole(&s[1], &t[1]), nx * ny);
    p = p.line([[0.0, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, 0.0]], "ink", 2.0).text([w / 2.0, -m], said(&a[0].args()[0]), "ink", 0);
    done(p.say(say!("Laid from one corner, {f} tiles stay whole and {c} places need a cut one, {n} places together", f = full, c = all - full, n = all)).done())
}
pub fn flooring(cx: &mut Cx, a: &[Expr]) -> R {
    let (m2, like) = (square(cx, &a[0])?, like(&a[0]).clone());
    let need = &m2 * &waste(cx, &a[2], CUTTING)?;
    let mut out = vec![];
    if a[1].args_of("Quantity").is_some() {
        let one = number(cx, &a[1], "m^2")?;
        if one.is_zero() {
            return cx.refuse(No::Input, "A pack covers more than nothing");
        }
        out.push(rule("packs", Expr::from(count(cx, &(&need / &one))?)));
    }
    out.extend([rule("with waste", area(cx, &need, &like)?), rule("floor", area(cx, &m2, &like)?)]);
    done(list(out))
}
pub fn carpet(cx: &mut Cx, a: &[Expr]) -> R {
    let like = &a[0].args()[0];
    // Rolls are 4 m wide, and 12 feet where people measure in feet
    let roll = match a[1].args().first().and_then(Expr::as_rat) { Some(n) if n.is_zero() => if imperial(like) { rat(int(12), "ft") } else { rat(int(4), "m") }, _ => a[1].clone() };
    if !is(&roll, "m") {
        return cx.refuse(No::Input, "The width of the roll is a length, such as 4 m");
    }
    let (s, w) = (metres(cx, &a[0])?, number(cx, &roll, "m")?);
    let u = if imperial(like) { "ft" } else { "m" };
    // Along either side, in as many strips as the roll asks for
    let ways = [(&s[0], &s[1]), (&s[1], &s[0])].map(|(long, wide)| ((wide / &w).ceil_rat(), long.clone()));
    let best = ways.iter().min_by(|a, b| (&a.0 * &a.1).cmp(&(&b.0 * &b.1)).then(a.0.cmp(&b.0))).cloned().unwrap_or((int(1), int(1)));
    let long = &best.0 * &best.1;
    let m2 = &long * &w;
    let floor = &s[0] * &s[1];
    cx.note(say!("From a roll {w} wide. That is an assumption: change it with Roll, or write from a 5 m roll", w = &roll));
    cx.note(if best.0 > int(1) { say!("In {n} strips side by side, all with the pile in one direction. A pattern that has to meet takes more", n = Expr::rat(best.0.clone())) } else { "In one piece, without a seam".into() });
    done(list(vec![rule("length from the roll", rat(number(cx, &rat(long, "m"), u)?, u)), rule("carpet to buy", area(cx, &m2, like)?), rule("floor", area(cx, &floor, like)?)]))
}
pub fn wallpaper(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, h, r) = (metres(cx, &a[0])?, number(cx, &a[1], "m")?, metres(cx, &a[2])?);
    let repeat = number(cx, &a[3], "m")?;
    // Ten centimetres to trim; with a pattern every strip begins at the same place of it
    let strip = &h + &Rat::frac(1, 10);
    let strip = if repeat.is_zero() { strip } else { &(&strip / &repeat).ceil_rat() * &repeat };
    let each = (&r[0] / &strip).floor_rat();
    if each.is_zero() {
        return cx.refuse(No::Input, "One roll is shorter than the wall is high");
    }
    let strips = (&(&(&s[0] + &s[1]) * &int(2)) / &r[1]).ceil_rat();
    let n = count(cx, &(&strips / &each))?;
    cx.note(say!("From rolls of {l} by {w}, the usual size in Europe; change it with Roll. Each strip is cut {t} long, 10 cm more than the wall for trimming", l = &a[2].args()[0], w = &a[2].args()[1], t = rat(strip, "m")));
    cx.note("Doors and windows are not taken off. One roll to spare from the same batch is usual");
    done(list(vec![rule("rolls", Expr::from(n)), rule("strips", Expr::rat(strips)), rule("strips from one roll", Expr::rat(each))]))
}

// ---------- by volume ----------

/// Litres and cubic metres, or cubic feet and yards.
fn volumes(cx: &Cx, m3: &Rat, like: &Expr) -> R<Vec<Expr>> {
    let u = if imperial(like) { [("cubic yards", "yd^3"), ("cubic feet", "ft^3")] } else { [("volume", "m^3"), ("in litres", "L")] };
    u.into_iter().map(|(n, u)| { let v = number(cx, &rat(m3.clone(), "m^3"), u)?; Ok(rule(n, rat(round(&v, if v > int(100) { 0 } else { 3 }), u))) }).collect()
}
fn bags(cx: &mut Cx, m3: &Rat, bag: &Expr, out: &mut Vec<Expr>) -> R<()> {
    if bag.args_of("Quantity").is_some() {
        let one = number(cx, bag, "L")?;
        if one.is_zero() {
            return cx.refuse(No::Input, "A bag holds more than nothing");
        }
        let n = count(cx, &(&(m3 * &int(1000)) / &one))?;
        out.insert(0, rule("bags", Expr::from(n)));
    }
    Ok(())
}
const MASS: &str = "One cubic metre of ordinary concrete weighs about 2.4 t. How thick it has to be, how strong and what goes under it is not answered here";
pub fn slab(cx: &mut Cx, a: &[Expr]) -> R {
    let (bare, more) = (cubic(cx, &a[0])?, waste(cx, &a[1], SPILLING)?);
    let m3 = &bare * &more;
    let mut out = volumes(cx, &m3, &a[0].args()[0])?;
    if more != int(1) {
        let v = volumes(cx, &bare, &a[0].args()[0])?;
        out.insert(0, rule("without extra", v[0].args()[1].clone()));
    }
    out.push(rule("weight", rat(round(&(&m3 * &Rat::frac(24, 10)), 2), "t")));
    cx.note(MASS);
    done(list(out))
}
pub fn holes(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=100_000).contains(n)) else { return cx.refuse(No::Input, "The number of holes is a whole number above 0") };
    let (d, t) = (number(cx, &a[1], "m")?.to_f64(), number(cx, &a[2], "m")?.to_f64());
    let one = std::f64::consts::PI * d * d / 4.0 * t;
    let Some(m3) = Rat::from_f64((one * n as f64 * 1e6).round() / 1e6).filter(|v| v.to_f64() > 0.0) else { return cx.refuse(No::Input, "These holes are too small to fill") };
    let m3 = &round(&m3, 6) * &waste(cx, &a[3], SPILLING)?;
    let mut out = volumes(cx, &m3, &a[1])?;
    out.push(rule("weight", rat(round(&(&m3 * &int(2400)), 0), "kg")));
    cx.note("The whole hole is filled; the post in it takes some room away");
    cx.note(MASS);
    done(list(out))
}
pub fn fill(cx: &mut Cx, a: &[Expr]) -> R {
    let m3 = cubic(cx, &a[0])?;
    let mut out = volumes(cx, &m3, &a[0].args()[0])?;
    bags(cx, &m3, &a[1], &mut out)?;
    cx.note("Length times width times depth. Loose soil, bark and gravel settle, so a tenth more is usual");
    done(list(out))
}
pub fn aquarium(cx: &mut Cx, a: &[Expr]) -> R {
    let m3 = cubic(cx, &a[0])?;
    let l = &m3 * &int(1000);
    cx.note("The whole box, filled to the edge. Glass, gravel and the space at the top take a tenth or more away");
    done(list(vec![rule("litres", rat(round(&l, 1), "L")), rule("US gallons", rat(round(&number(cx, &rat(l.clone(), "L"), "gal")?, 1), "gal")), rule("weight of the water", rat(round(&l, 0), "kg"))]))
}
pub fn round_pool(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, t) = (number(cx, &a[0], "m")?.to_f64(), number(cx, &a[1], "m")?.to_f64());
    let Some(l) = Rat::from_f64((std::f64::consts::PI * d * d / 4.0 * t * 1000.0).round()).filter(|v| v.to_f64() >= 1.0) else { return cx.refuse(No::Input, "This holds less than a litre") };
    cx.note("Straight walls, filled to the edge. Pools are mostly filled to nine tenths of their height");
    done(list(vec![rule("litres", rat(l.clone(), "L")), rule("US gallons", rat(round(&number(cx, &rat(l.clone(), "L"), "gal")?, 0), "gal")), rule("weight of the water", rat(l, "kg"))]))
}
pub fn bricks(cx: &mut Cx, a: &[Expr]) -> R {
    let m2 = square(cx, &a[0])?;
    let (b, j) = (metres(cx, &a[1])?, number(cx, &a[2], "m")?);
    let one = &(&b[0] + &j) * &(&b[1] + &j);
    let bare = &m2 / &one;
    let all = &bare * &waste(cx, &a[3], CUTTING)?;
    let n = count(cx, &all)?;
    cx.note(say!("A single skin, half a brick thick (102.5 mm), laid lengthwise: bricks of {l} by {h} with a joint of {j}. A wall a whole brick thick takes twice as many. The size is an assumption, the usual one in Britain; change it with Brick. Strength and safety are not answered here", l = &a[1].args()[0], h = &a[1].args()[1], j = &a[2]));
    done(list(vec![rule("bricks", Expr::from(n)), rule("for a square metre", Expr::rat(round(&one.recip(), 1))), rule("without waste", Expr::from(count(cx, &bare)?))]))
}
pub fn spread(cx: &mut Cx, a: &[Expr]) -> R {
    let g = &square(cx, &a[0])? * &number(cx, &a[1], "g/m^2")?;
    cx.note("The amount for a square metre stands on the pack");
    done(if g >= int(1000) { rat(&g * &Rat::frac(1, 1000), "kg") } else { rat(g, "g") })
}
pub fn panels(cx: &mut Cx, a: &[Expr]) -> R {
    // A board stands at every post but one more post than gaps
    let (l, gap) = (number(cx, &a[0], "m")?, number(cx, &a[1], "m")?);
    let n = count(cx, &(&l / &gap))?;
    cx.note(say!("In a straight line with a post at both ends, at most {g} apart. A closed fence round a garden needs one post less", g = &a[1]));
    done(list(vec![rule("posts", Expr::from(n + 1)), rule("fields", Expr::from(n)), rule("distance between posts", rat(round(&(&l / &int(n)), 3), "m"))]))
}
pub fn stitches(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(per) = a[1].as_rat() else { return cx.refuse(No::Input, "The number of stitches is a number") };
    let n = &(&number(cx, &a[0], "cm")? * &per) / &int(10);
    cx.note("From a swatch of 10 cm, rounded to the next whole stitch. A pattern needs a multiple of its repeat, and edge stitches come on top");
    done(Expr::rat(round(&n, 0)))
}
