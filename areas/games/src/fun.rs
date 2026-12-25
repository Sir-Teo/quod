//! Jokes, riddles, and questions out of books and films. Each says that it is one.
use crate::small::done;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const JOKES: [&str; 20] = [
    "Why was six afraid of seven? Because seven eight nine.",
    "There are 10 kinds of people: those who understand binary numbers and those who do not.",
    "Parallel lines have so much in common. It is a pity they never meet.",
    "Why did the student wear glasses in the maths lesson? To improve division.",
    "What do you call a number that cannot sit still? A roamin' numeral.",
    "Why was the obtuse angle upset? Because it was never right.",
    "Why did the two fours skip lunch? They already eight.",
    "How do you make seven even? Take away the s.",
    "Why is the maths book so sad? It is full of problems.",
    "What does the zero say to the eight? Nice belt.",
    "A statistician can have the head in an oven and the feet in ice, and on average feels fine.",
    "Why did the triangle feel sorry for the circle? It is pointless.",
    "What is a mathematician's favourite season? Sum-mer.",
    "An infinite crowd of mathematicians enters a bar. The first orders one beer, the second half a beer, the third a quarter. The barkeeper pours two and says: know your limits.",
    "Why do plants hate algebra? It gives them square roots.",
    "Why do programmers mix up Halloween and Christmas? Because Oct 31 is Dec 25.",
    "What do you get when you cross a mosquito with a mountain climber? Nothing. You cannot cross a vector with a scalar.",
    "Why was the fraction worried about marrying the decimal? It would have to convert.",
    "I had an argument with a 90 degree angle. It turned out that it was right.",
    "Decimals always win an argument. They have a point.",
];
/// The riddles are old and nobody's; the words are ours.
const RIDDLES: [(&str, &str); 14] = [
    ("What has keys and opens no lock?", "a piano"),
    ("What gets wetter the more it dries?", "a towel"),
    ("What has hands and cannot clap?", "a clock"),
    ("What goes up and never comes down?", "your age"),
    ("What has to be broken before you can use it?", "an egg"),
    ("What has a neck and no head?", "a bottle"),
    ("The more you take away from it, the larger it gets. What is it?", "a hole"),
    ("What has cities without houses, forests without trees and water without fish?", "a map"),
    ("What belongs to you, but others use it more than you do?", "your name"),
    ("What can travel around the world and stays in a corner?", "a stamp"),
    ("What walks on four legs in the morning, on two at noon and on three in the evening?", "a human being: a baby on all fours, a grown-up, and an old one with a stick. The Sphinx asked it of Oedipus"),
    ("A bat and a ball cost 1.10 together. The bat costs 1.00 more than the ball. What does the ball cost?", "0.05, for 1.05 + 0.05 = 1.10. Most people say 0.10, and then the bat would cost only 0.90 more"),
    ("The lilies on a pond cover twice as much each day and all of it after 48 days. When was half of it covered?", "after 47 days"),
    ("A snail climbs 3 m up a wall of 10 m by day and slips 2 m back at night. On which day is it at the top?", "on the 8th. After 7 days and nights it is at 7 m, and then it climbs the last 3 m"),
];
pub fn joke(cx: &mut Cx, _: &[Expr]) -> R {
    let k = cx.random("joke")?.below(JOKES.len() as u64) as usize;
    done(Expr::str(JOKES[k]))
}
pub fn riddle(cx: &mut Cx, a: &[Expr]) -> R {
    let k = match a[0].as_i64() { Some(0) => cx.random("riddle")?.below(RIDDLES.len() as u64) as usize, Some(n) if (1..=RIDDLES.len() as i64).contains(&n) => n as usize - 1, _ => return cx.refuse(No::Input, say!("There are {n} riddles here, from number 1 on", n = RIDDLES.len())) };
    cx.note(say!("This is riddle number {n}. For the answer ask: answer to riddle {n}", n = k + 1));
    done(Expr::str(RIDDLES[k].0))
}
pub fn riddle_answer(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((q, s)) = a[0].as_i64().filter(|n| *n > 0).and_then(|n| RIDDLES.get(n as usize - 1)) else { return cx.refuse(No::Input, say!("There are {n} riddles here, from number 1 on", n = RIDDLES.len())) };
    cx.note(say!("The question was: {q}", q));
    done(Expr::str(*s))
}
pub fn ultimate(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("That is what the computer Deep Thought says in The Hitchhiker's Guide to the Galaxy by Douglas Adams, after seven and a half million years. It is a joke, and what the question was nobody knows");
    done(Expr::from(42))
}
/// Questions that are quotations, with an answer in kind.
pub fn quoted(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, why) = match a[0].as_str() {
        Some("woodchuck") => ("as much wood as a woodchuck could, if a woodchuck could chuck wood", "A tongue twister, and not a measurement"),
        Some("swallow") => ("African or European?", "From the film Monty Python and the Holy Grail"),
        Some("chicken") => ("to get to the other side", "A joke that was old in 1847, when The Knickerbocker printed it"),
        Some("egg") => ("the egg: animals laid eggs long before there were chickens", "So it is if any egg counts. If only an egg laid by a chicken counts, it is the chicken"),
        Some("fox") => ("ring-ding-ding, says the song. Real foxes bark and scream", "A song by Ylvis"),
        Some("divide by zero") => ("nothing: there is no number that gives 1 when it is multiplied by 0", "No universe is harmed by trying"),
        _ => return cx.refuse(No::Input, "This one is not in the list here"),
    };
    cx.note(why);
    done(Expr::str(t))
}
pub fn is_quote(e: &Expr) -> bool {
    matches!(e.as_str(), Some("woodchuck" | "swallow" | "chicken" | "egg" | "fox" | "divide by zero"))
}
pub fn read_quote(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.strip_prefix("the ").unwrap_or(&t);
    let e = Expr::str(match t { "zero" | "0" => "divide by zero", t => t });
    is_quote(&e).then_some(e)
}
