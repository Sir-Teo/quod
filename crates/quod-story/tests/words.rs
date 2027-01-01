//! Every class of words has specimens, those that must be refused too, and every word of a class is tried in a story.
use quod_story::{frames, read, Outcome};

fn list(name: &str) -> Vec<Vec<String>> {
    let p = format!("{}/data/words/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let t = std::fs::read_to_string(p).unwrap();
    t.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('|').map(|x| x.trim().to_string()).collect()).collect()
}
/// The words of a class whose meaning has this in it
fn words(name: &str, class: &str, fact: &str) -> Vec<String> {
    let mut v: Vec<String> = list(name).into_iter().filter(|l| l[1] == class && l.get(2).is_some_and(|m| m.split(',').any(|x| x.trim() == fact)))
        .flat_map(|l| l[0].split(',').map(|w| w.trim().split('/').next().unwrap().to_string()).collect::<Vec<_>>()).collect();
    v.sort();
    v.dedup();
    assert!(!v.is_empty(), "no {class} with \"{fact}\"");
    v
}
/// The answer, or nothing if there is none
fn told(story: &str) -> Option<String> {
    match read(story) { Outcome::Answer(r) => Some(r.found.unwrap().text.join(" and ")), _ => None }
}
fn check(all: &[(&str, &str)]) {
    let bad: Vec<String> = all.iter().filter_map(|(s, want)| {
        let got = told(s);
        let good = if *want == "refuse" { got.is_none() } else { got.as_ref().is_some_and(|g| g == want || g.split(' ').next() == Some(want)) };
        (!good).then(|| format!("{s}\n   want {want}, got {got:?}"))
    }).collect();
    assert!(bad.is_empty(), "{} of {}:\n{}", bad.len(), all.len(), bad.join("\n"));
}
#[test]
fn nouns() {
    check(&[
        // is, whole: the kind above
        ("There are 4 cows and 3 hens in the yard. How many animals are there?", "7"),
        ("There are 4 roses and 3 tulips in the vase. How many roses are there?", "4"),
        // legs, wheels
        ("There are 4 cows and 3 hens in the yard. How many legs do they have altogether?", "22"),
        ("There are 2 cars and 3 bicycles in the garage. How many wheels are there?", "14"),
        ("There are 2 cows and 3 frogs in the yard. How many legs are there?", "refuse"),
        // mass: measured, not counted
        ("Rita has 2 kg of flour. She uses 700 g of flour. How much flour does she have left?", "1,300 g"),
        // attr: what is told of a thing
        ("The length of the rope is 12 m. How long is the rope?", "12 metres"),
        // price, total, profit
        ("The price of a lamp is 40 euros. How much do 3 lamps cost?", "120 euros"),
        ("A shop buys a lamp for 40 euros and sells it for 55 euros. How much profit does the shop make?", "15 euros"),
        ("A shop buys 3 lamps for 40 euros each and sells 2 lamps for 55 euros each. How much profit does the shop make?", "refuse"),
        // cut, extra
        ("A coat costs 80 euros. There is a discount of 25 percent. How much does the coat cost now?", "60 euros"),
        // pair: one or the other
        ("There are 28 pupils in the class. 16 are girls. How many boys are there?", "12"),
        // when, event
        ("The lesson begins at 8:15 am and lasts 45 minutes. When does it end?", "9:00 am"),
        // a colour is no thing
        ("Jonas has 5 red, 8 green and 4 blue balls. How many balls does he have?", "17"),
        ("Jonas has 5 red, 8 green and 4 blue balls. How many green balls does he have?", "8"),
        // unknown things are counted all the same
        ("Tom has 5 snorbs. He gets 3 snorbs. How many snorbs does he have now?", "8"),
    ]);
}
#[test]
fn every_kind_is_counted_with_its_like() {
    for (whole, other) in [("animal", "cow"), ("flower", "rose"), ("fruit", "apple")] {
        for n in words("things", "noun", &format!("is {whole}")) {
            if n == other || n.contains(' ') { continue }
            let s = format!("A child draws 3 {other}s. Tom has a {n}. How many {whole}s are there?");
            assert!(told(&s).is_none_or(|a| a.starts_with("4 ")), "{s}");
            let s = format!("There is one {n} in the picture. How many {whole}s are in the picture?");
            assert!(told(&s).is_none_or(|a| a.starts_with("1 ")), "{s} {:?}", told(&s));
        }
    }
}
#[test]
fn names() {
    let (mut right, mut all) = (0, 0);
    for (he, no) in [("he", "she"), ("she", "he")] {
        for n in words("names", "name", he) {
            let story = |p: &str| format!("{n} has 15 beads. {p} loses 4 beads. How many beads does {n} have now?");
            let p = |w: &str| w[..1].to_uppercase() + &w[1..];
            all += 1;
            match told(&story(&p(he))) { Some(a) => { assert_eq!(a, "11 beads", "{n}"); right += 1 } None => eprintln!("{n} is not read") }
            // Some names are used for both
            let both = words("names", "name", no).contains(&n);
            if !both { assert!(told(&story(&p(no))).is_none(), "{n} is {no}") }
        }
    }
    assert_eq!(right, all);
}
/// The name of a person changes nothing
#[test]
fn renamed() {
    let story = |a: &str, b: &str| format!("{a} has 14 stamps. {b} has twice as many stamps as {a}. {b} gives {a} 5 stamps. How many stamps does {b} have now?");
    for (a, b) in [("Tom", "Ann"), ("Ann", "Tom"), ("Quirin", "Yella"), ("Max", "Ben")] { assert_eq!(told(&story(a, b)).as_deref(), Some("23 stamps"), "{a} {b}") }
}
#[test]
fn units() {
    let (mut n, mut bad) = (0, vec![]);
    for l in list("units") {
        let forms: Vec<&str> = l[3].split_whitespace().collect();
        let (one, many) = (l[0].split("_(").next().unwrap(), forms[0]);
        let story = match l[2].split(' ').next().unwrap() {
            "len" => format!("A rope is 7 {many} long. Tim cuts off 3 {many}. How many {many} long is the rope now?"),
            "mass" => format!("A sack weighs 7 {many}. A box weighs 3 {many}. How many {many} heavier is the sack?"),
            "vol" => format!("There are 7 {many} of water in a pot. Tim takes out 3 {many}. How many {many} of water are left in the pot?"),
            "money" => format!("Tim has 7 {many}. He spends 3 {many}. How many {many} does he have left?"),
            _ => continue,
        };
        n += 1;
        let got = told(&story);
        // Never another number; a word that is also something else may be refused
        if let Some(g) = &got { assert!(g.starts_with("4 "), "{story} {g}") } else { bad.push(one.to_string()) }
    }
    assert!(n > 15 && bad.len() <= 4, "not read: {bad:?} of {n}");
    check(&[
        ("A ribbon is 3 m long. Tina cuts off 80 cm. How long is the ribbon now?", "220 cm"),
        ("A ribbon is 3 m long. Tina cuts off 80 g. How long is the ribbon now?", "refuse"),
        ("Tim has 7 euros. He spends 3 dollars. How many euros does he have left?", "refuse"),
        ("A walk takes 2 hours. How many minutes does the walk take?", "120 minutes"),
    ]);
}
#[test]
fn adjectives() {
    // Those that say what a part of a set is like
    for l in list("adjectives").iter().filter(|l| l[1] == "adj" && l[2].contains("state") && l[2].contains("not ")) {
        for w in l[0].split(',').map(str::trim) {
            let s = format!("There are 19 things in a box. 8 of them are {w}. How many are not {w}?");
            assert_eq!(told(&s).as_deref(), Some("11"), "{s}");
            let s = format!("There are 19 things in a box. 8 of them are {w}. How many are purple?");
            assert!(told(&s).is_none(), "{s}");
        }
    }
    check(&[
        ("The oak is 14 m high. The birch is 5 m lower than the oak. How high is the birch?", "9 metres"),
        ("Tom is 14 years old. Ann is 5 years younger than Tom. How old is Ann?", "9"),
        ("The pond is 3 m deep. The lake is 4 times as deep as the pond. How deep is the lake?", "12 metres"),
        ("A pen costs 3 euros. A book is 4 euros more expensive than a pen. How much does a book cost?", "7 euros"),
        ("A jacket costs 120 euros. In the sale it is 25% cheaper. How much does it cost now?", "90 euros"),
        ("Tom is taller than Ann. Ann is 140 cm tall. How tall is Tom?", "refuse"),
        ("The green box is 5 cm wider than the red box. How wide is the green box?", "refuse"),
    ]);
}
#[test]
fn small_words() {
    check(&[
        // now, first, then, left, together, each
        ("At first Tom had 20 nuts. Then he ate 6. How many nuts does he have now?", "14"),
        ("Tom ate 6 nuts. Now he has 14 nuts. How many nuts did he have at first?", "20"),
        ("Tom has 5 nuts. Ann has 8 nuts. How many nuts do they have together?", "13"),
        ("Tom buys 3 pens for 2 euros each. How much does he pay?", "6 euros"),
        // per
        ("A cook uses 4 kg of rice a day. How much rice does she use in 6 days?", "24 kg"),
        // in equal parts, and without that word
        ("Three children share 21 nuts equally. How many nuts does each child get?", "7"),
        // when: the day that is asked for
        ("Tom sold 7 lamps on Monday and 5 lamps on Tuesday. How many lamps did he sell on Tuesday?", "5"),
        ("Tom sold 7 lamps on Monday and 5 lamps on Tuesday. How many lamps did he sell on Sunday?", "refuse"),
        // about: not exact
        ("Tom has about 20 nuts. He eats 6 nuts. How many nuts does he have left?", "refuse"),
        // way: another direction of the same verb
        ("Tom has 20 nuts. He carries 6 nuts away. How many nuts does he have left?", "refuse"),
        // not
        ("Tom has 20 nuts. He does not eat 6 nuts. How many nuts does he have left?", "refuse"),
        ("Tom does not have 5 nuts. He gets 3 nuts. How many nuts does he have now?", "refuse"),
        ("There are not 5 cups on the table. Tom takes 3 cups. How many cups are on the table?", "refuse"),
        ("Tom has no nuts. He gets 3 nuts. How many nuts does he have now?", "3"),
        // whether it happens is open
        ("Tom has 20 nuts. He wants to eat 6 nuts. How many nuts does he have left?", "refuse"),
        ("Tom has 20 nuts. He could eat 6 nuts. How many nuts does he have left?", "refuse"),
        ("Tom has 20 nuts. He almost loses 6 nuts. How many nuts does he have left?", "refuse"),
        // after: what follows is how it is then
        ("Tom had 63 nuts. After he sold some, he had 41 nuts. How many nuts did he sell?", "22"),
        // back: to whoever gave them
        ("Ann had 14 pens. She lent 3 pens to Tom and he gave 1 back. How many pens does Ann have now?", "12"),
        // on average
        ("Ben scored 12, 15 and 9 points in three games. How many points did he score on average?", "12"),
    ]);
}
/// Events that have no file of their own
#[test]
fn other_events() {
    check(&[
        ("Tom owns 5 bikes and 3 cars. How many cars does he own?", "3"),
        ("Tom bought a ball for 4 euros. He paid with a 10 euro note and got 6 euros back. How much did the ball cost?", "refuse"),
        ("Tom bought a ball for 4 euros. He paid with a 10 euro note. How much did he get back?", "6 euros"),
        ("Ann pays 12 euros for 3 books. How much does one book cost?", "4 euros"),
        ("Eight books fit on a shelf. How many shelves does Tom need for 30 books?", "4"),
        ("Tom fills 5 jars with 12 beads each. How many beads does he use?", "60"),
        ("Two adults and four children go to the museum. Adults pay 9 euros and children 4 euros. What does it cost altogether?", "34 euros"),
    ]);
}
/// What a verb does to a stock must be one of the things its frames say, or nothing at all
#[test]
fn every_verb() {
    let all = frames();
    let mut verbs: Vec<String> = all.iter().map(|f| f.0.clone()).collect();
    verbs.dedup();
    let (mut right, mut bad) = (0, vec![]);
    for v in &verbs {
        let events: Vec<&str> = all.iter().filter(|f| f.0 == *v).map(|f| f.1.as_str()).collect();
        let s = format!("Tom had 17 beads. Then he had to {v} 6 beads. How many beads does Tom have now?");
        let plain = format!("Tom has 17 beads. Tom will {v} 6 beads. How many beads does Tom have then?");
        for s in [s, plain] {
            let Some(a) = told(&s) else { continue };
            let n = a.split(' ').next().unwrap();
            let may = events.iter().any(|e| match *e {
                "gain" | "make" | "buy" | "take" | "arrive" => n == "23",
                "lose" | "use" | "move" | "sell" | "leave" | "spend" => n == "11",
                // Verbs that say what is there now, or that change nothing
                "have" | "finally" => n == "6",
                "do" | "note" | "need" | "part" | "place" | "pack" | "share" | "hold" => n == "17",
                _ => false,
            });
            if may { right += 1 } else { bad.push(format!("{s} {a} {events:?}")) }
        }
    }
    assert!(verbs.len() > 200, "{} verbs", verbs.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    eprintln!("{right} answers for {} verbs", verbs.len());
}
/// Every event that a verb names is one the reader knows
#[test]
fn every_frame() {
    const KNOWN: &[&str] = &["have", "change_back", "crowd", "fill", "fit", "mix", "pay", "room", "stream", "tender"];
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/events");
    let files: Vec<String> = std::fs::read_dir(dir).unwrap().map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap()).collect();
    for (v, e) in frames() { assert!(KNOWN.contains(&e.as_str()) || files.iter().any(|f| f.lines().any(|l| l == format!("event {e}"))), "{v}: {e}") }
}
/// Stories that lie close to one that is read, where a careless reading would drop or misplace a number
#[test]
fn traps() {
    check(&[
        ("Leo has 8 marbles and Max has 5. Leo loses 2 marbles to Max. How many marbles does Max have now?", "7"),
        ("Paul drinks 3 cups of tea a day, his wife drinks 2. How many cups do they drink in a week?", "refuse"),
        ("Paul drinks 3 cups of tea a day and his wife drinks 2 cups a day. How many cups do they drink in a week?", "35"),
        ("Sam has 6 cats. Two of them had 3 kittens each. How many kittens are there?", "6"),
        ("Tess had 4 rabbits. Each had 5 babies. How many rabbits does Tess have now?", "refuse"),
        ("A plank of 3 m is sawn into pieces of 45 cm. How many whole pieces are there, and how much is left?", "refuse"),
        ("Tom has 12 nuts. Ann eats 5 nuts. How many nuts does Tom have?", "refuse"),
        ("Oma bakes 24 cookies. The dog eats 5. How many cookies are left?", "19"),
        ("Tom has 12 nuts. He gives 3 nuts each to two friends. How many nuts does he have left?", "6"),
        ("Lars is 10 years old. His brother is 3 years older and his sister is 2 years younger. How old is his sister?", "refuse"),
        ("There are 20 cars in the car park. 8 are red. 5 leave. How many red cars are in the car park now?", "refuse"),
        ("A man has 5 daughters. Each daughter has one brother. How many children does the man have?", "refuse"),
        ("If 3 shirts dry in 2 hours, how long do 6 shirts take to dry?", "2 hours"),
        ("Peter buys a book for 8 euros. He pays with a 10 euro note and gets 3 euros back. How much did the book cost?", "refuse"),
        ("I babysat for 12 euros an hour. How much did I earn?", "refuse"),
        // the singular of a word that is in no list
        ("Ada has 9 trovies. She buys a trovie. How many trovies does she have now?", "refuse"),
    ]);
}
/// Every number that is told matters, or is named as not needed, or was rounded away
#[test]
fn every_number_matters() {
    let story = |n: [i64; 4]| format!("Mia has {} shells. She finds {} shells and gives {} shells to Ben. Then she loses {} shells. How many shells does she have now?", n[0], n[1], n[2], n[3]);
    let all = [40, 9, 5, 7];
    assert_eq!(told(&story(all)).as_deref(), Some("37 shells"));
    for i in 0..4 { let mut n = all; n[i] += 1; assert_eq!(told(&story(n)), Some(format!("{} shells", if i < 2 { 38 } else { 36 }))) }
}
#[test]
fn unknown_words() {
    check(&[
        ("Tom has 17 beads. He grunkles 6 beads. How many beads does he have now?", "refuse"),
        ("Tom has 17 beads. Zark grunk 6 beads. How many beads does he have now?", "refuse"),
        ("Tom has 17 beads. He loses 6 beads perchance if. How many beads does he have now?", "refuse"),
        ("Tom has 17 beads. How many beads does Ann have?", "refuse"),
        ("Tom has 17 beads. He loses some beads. How many beads does he have now?", "refuse"),
    ]);
}
