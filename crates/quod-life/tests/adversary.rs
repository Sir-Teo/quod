//! Questions that once produced a wrong answer, a hang or a misreading, with truths worked out
//! outside this crate (mpmath, sympy, Python's fractions and datetime). Today is 23 December 2026.
use quod_life::{ask, Date, Status, Value};

fn get(s: &str) -> Option<Result<quod_life::LifeAnswer, String>> {
    ask(s, Some(Date::new(2026, 12, 23).unwrap()))
}
fn said(s: &str) -> String {
    match get(s) {
        None => "none".into(),
        Some(Err(e)) => format!("refused: {e}"),
        Some(Ok(a)) => a.result,
    }
}
#[test]
fn right_answers() {
    for (q, want) in [
        // Bags: the number drawn follows from what is asked
        ("a bag has 5 red and 3 blue marbles, probability of drawing 2 red", "5/14"),
        ("a bag has 5 red and 3 blue marbles, probability both are blue", "3/28"),
        ("a bag has 5 red and 3 blue marbles, what is the probability of drawing a red one then a blue one", "15/56"),
        ("a bag has 5 red and 3 blue marbles, draw 2, probability they are different colors", "15/28"),
        ("a bag has 3 red, 3 blue and 3 green marbles, draw 3, probability one of each color", "9/28"),
        ("a bag has 3 red, 3 blue and 3 green marbles, draw 3 with replacement, probability one of each color", "2/9"),
        ("a bag has 3 red, 3 blue and 3 green marbles, draw 3, probability of red then red then red", "1/84"),
        ("a bag has 3 red, 3 blue and 3 green marbles, probability of red or blue", "2/3"),
        ("bag with 5 red 3 blue 2 green, probability of not green", "4/5"),
        ("a box contains 3 white, 4 red and 5 black balls. three balls are drawn at random. probability that none is red", "14/55"),
        ("a jar has 10 marbles, 4 of which are red. pick 3 marbles, probability exactly 2 are red", "3/10"),
        ("a bag contains 5 red balls and 7 blue balls, two balls are drawn one after the other without replacement, probability first is red and second is blue", "35/132"),
        // Cards: 52 is the size of the deck, not the number drawn
        ("what is the probability that a king is drawn from a deck of 52 cards", "1/13"),
        ("two cards are drawn from a deck of 52 cards without replacement. find the probability that both are kings", "1/221"),
        ("probability of all four aces in a 13 card hand", "11/4165"),
        // Dice
        ("roll two dice probability both are 6", "1/36"),
        ("roll two dice probability of 6 and 6", "1/36"),
        ("roll 3 dice probability all are at least 5", "1/27"),
        ("probability of rolling an even number twice", "1/4"),
        ("probability of rolling a prime twice in 3 rolls", "3/8"),
        ("probability of rolling a total of 7 or 11 with two dice", "2/9"),
        ("roll two dice probability the total is not 7", "5/6"),
        ("roll 5 dice, probability of exactly three 6s", "125/3888"),
        ("roll 4 dice probability no 6", "625/1296"),
        ("two dice, probability neither is 6", "25/36"),
        ("box of 12 with 3 defective, 4 chosen, probability none defective", "14/55"),
        // Coins: "exactly" in a run
        ("probability of exactly 3 heads in a row in 5 flips", "5/32"),
        ("probability of exactly 0 heads in a row in 5 flips", "1/32"),
        ("probability of 3 heads in a row in 5 flips", "1/4"),
        // Textbook sentences
        ("the probability of rain is 0.3 each day. what is the probability of no rain in 7 days", "823543/10000000"),
        ("the probability that a student passes is 0.8. if 10 students take the exam what is the probability that exactly 8 pass", "589824/1953125"),
        ("a machine produces 2% defective items. in a sample of 50 what is the probability of at most 1 defective", "0.7357713945"),
        ("the average number of accidents per month is 3. what is the probability of 5 accidents next month", "0.1008188134"),
        ("a call center gets 5 calls per hour, probability of 8 calls in 2 hours", "0.1125990321"),
        ("in how many ways can a committee of 3 men and 2 women be chosen from 7 men and 5 women", "350"),
        ("derangements of 5 letters", "44"),
        // Distributions
        ("P(2<=X<=5) binomial n=10 p=1/3", "1792/2187"),
        ("t distribution 10 degrees of freedom P(T>2.228)", "0.02500588591"),
        ("P(Z<1000)", "within 7 × 10^-49 of 1"),
        // One order for every date in a question
        ("days between 13/2/2025 and 3/4/2025", "49 days"),
        ("days between 25/12/2025 and 1/2/2026", "38 days"),
        ("days between 03/04/2024 and 25/12/2024", "266 days"),
        ("days between 1/13/2025 and 2/1/2025", "19 days"),
        ("days until 1 january 2020", "2,548 days ago"),
        // Percentages asked backwards
        ("50 is 10% more than what", "500/11"),
        ("60 is 20% less than what", "75"),
        ("what number increased by 20% is 60", "50"),
        ("what is 50 increased by 10%", "55"),
        ("30 is what percent less than 40", "25% less"),
        ("50 is what percent more than 80", "37.5% less"),
        // Work and movement
        ("5 workers 10 days, how many workers for 2 days", "25 workers"),
        ("6 machines take 4 hours, how long do 3 machines take", "8 hours"),
        ("car A at 80 mph leaves 1 hour after car B at 60 mph, when does A catch up", "3 hours after the faster one starts"),
        ("a train leaves at 3 pm at 80 mph and another left at 1 pm at 60 mph, when does the first catch up", "9:00 pm"),
        ("drive half the time at 60 mph and half the time at 40 mph, average speed", "50 mph"),
        ("a car travels 100 km in 1.5 hours, average speed", "about 66.67 km/h"),
        // Lists
        ("average of the numbers 1 to 100", "50.5"),
        ("mean of 1..10", "5.5"),
        ("sum of 2, 4, ..., 100", "2,550"),
        ("interquartile range of 1 to 9", "5"),
        ("median of 1, 2, 3 to 6", "3.5"),
        ("mean of 1, 2, ..., 5, 100", "115/6"),
        ("mean of 10, 8, ..., 2", "6"),
        ("mean of 1 000 and 3 000", "2,000"),
        ("mean of 1'000 and 3'000", "2,000"),
        ("mean of $10, $20, $40", "$23.33"),
        // Surveys
        ("sample size for 3% margin of error 95% confidence", "1,068"),
        ("confidence interval for 0 out of 20", "0.00% to 16.11%"),
        ("95% confidence interval for 20 out of 20", "83.89% to 100.00%"),
        ("95% confidence interval for 520 out of 1000", "48.90% to 55.10%"),
        // Money
        ("what will $100 be worth in 20 years with 3% inflation", "$55.37"),
        ("100 dollars 10 years ago is worth how much today at 3% inflation", "$134.39"),
        ("i borrow 5000 at 12% for 2 years, how much do i pay in total", "5,648.82"),
        ("how much must i invest to have 10000 in 5 years at 4%", "8,219.27"),
        ("how much must i save to have 10000 in 5 years at 4%", "150.83 a month"),
        ("cost 40 sell 60 what is the margin", "33.333333%"),
        ("my current grade is 92%. the final exam is worth 25%. what do i need to get 90%", "84"),
        ("what do i need on the final to get a 90 if my current grade is 85% and the final is worth 30%", "about 101.6667"),
        ("what grade do i need on the final if i have 85% and the final is 30% and i want 90%", "about 101.6667"),
        ("if 5 pencils cost $2 how much do 12 cost", "$4.80"),
        ("at least 2 rainy days in 7 days if chance of rain is 30%", "1676457/2500000"),
        // Large, and once endless
        ("how many people for 100% chance of shared birthday with 100000 days in a year", "100,001 people"),
        ("probability of 20 heads in a row in 100000 flips", "0.04655696497"),
    ] {
        assert_eq!(said(q), want, "{q}");
    }
}
#[test]
fn refuses_what_it_cannot_mean() {
    for (q, part) in [
        ("average of 5'10 and 6'2", "feet and inches"),
        ("mean of 5'10\" and 6'2\"", "feet and inches"),
        ("25:00 to 3:00", "not on the clock"),
        ("24:00 to 1:00", "not on the clock"),
        ("5:75 to 6:00", "not on the clock"),
        ("confidence interval 150% for 1,2,3", "between 0% and 100%"),
        ("hypergeometric N=5 K=7 n=5 P(X=2)", "at least as many items"),
        ("probability of yahtzee twice", "one such roll first"),
        ("twice the probability of rolling a 6", "one question at a time"),
        ("a bag has 5 red and 3 blue marbles, probability of drawing at least 1 red", "how many are drawn"),
        ("a bag has 3 red, 3 blue and 3 green marbles, draw 4, probability one of each color", "add up to 3"),
        ("expected number of 3 heads in 10 flips", "don't know what"),
        ("50 is 100% less than what", "always leaves 0"),
        ("age if born 2030", "after 2026"),
        ("mean of 1 to 1000000", "at most 5,000"),
        ("20% birthday problem with 23 people", "“20”"),
        ("mode 7 of 1 2 2 3", "first number"),
        ("probability that two people share a birthday in a room of 20% 23", "I would rather ask"),
        ("mean of 1 to 3 and 5 to 7", "equal steps"),
    ] {
        let s = said(q);
        assert!(s.starts_with("refused") && s.contains(part), "{q}: {s}");
    }
}
#[test]
fn claims_no_more_than_it_knows() {
    let status = |s: &str| get(s).unwrap().unwrap().status;
    // Welch's p-value and survey intervals rest on approximations; Student's pooled test does not
    assert!(matches!(status("t test 1,2,3,4 vs 2,4,6,9"), Status::Estimate));
    assert!(matches!(status("confidence interval for 0 out of 20"), Status::Estimate));
    let a = get("a car travels 100 km in 1.5 hours, average speed").unwrap().unwrap();
    assert!(a.notes.iter().any(|n| n.contains("200/3")));
    assert!(matches!(&a.value, Value::Rational(x) if x.to_string() == "200/3"));
    assert!(get("99.99999999999999% confidence interval for 1,2,3").unwrap().unwrap().read_as.contains("99.99999999999999%"));
    // The other reading of N(100, 15) is on the page
    assert!(get("P(X>110) for N(100,15)").unwrap().unwrap().alternatives.iter().any(|a| a.result == "0.0049116373"));
}
/// A word that changes the question must change the answer or be refused, wherever it stands.
#[test]
fn no_word_is_dropped_in_silence() {
    for q in [
        "probability of rolling a 6 in 4 rolls", "probability of 3 heads in 5 flips", "probability of drawing 2 aces in 5 cards", "how many ways to choose 3 people from 10",
        "how many ways to arrange 5 books", "handshakes among 10 people", "15% of 80", "increase 80 by 15%", "1000 at 5% for 3 years compounded annually", "days until christmas",
        "days between 2024-03-01 and 2024-04-01", "300 miles at 60 mph how long", "mean of 3, 4, 8", "binomial n=10 p=0.3 P(X=4)", "20% off 45", "how many 4 digit pins",
        "normal mean 100 sd 15 P(X>120)", "a bag has 5 red and 3 blue marbles, draw 3, probability of at least 1 red", "birthday problem with 23 people",
    ] {
        let base = said(q);
        assert!(base != "none" && !base.starts_with("refused"), "{q}: {base}");
        let w: Vec<&str> = q.split(' ').collect();
        for extra in ["except", "not", "-5", "20%", "7", "twice"] {
            for i in 0..=w.len() {
                let mut v = w.clone();
                v.insert(i, extra);
                let s = v.join(" ");
                assert_ne!(said(&s), base, "{s}");
            }
        }
    }
}
