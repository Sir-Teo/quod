//! Exercises: made backwards from an answer that comes out well, judged for value and for form, with hints that are the rules
//! of the steps, and sheets with a key to print. The same sheet has the same exercises for ever.
//!
//! Typical questions: practice problems for quadratic equations | ten fraction exercises with answers | hard percentage
//! questions | multiplication worksheet | what can I practise | another one like this
//! Truth: 10,000 exercises of each topic, solved again by SymPy and Python fractions
//! Traps: a sheet that is printed must come again, so make.rs is frozen; right work that is written in an unusual way is never
//! marked wrong: value and form are two questions, and what cannot be read is said to be unread; one exercise with two readings
//! Later: exercises in every area through its own rules, word problems, guided work in several steps, sheets of several topics
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Entry};
mod dress;
mod judge;
mod make;
mod sheet;

/// What stands around a topic when somebody wants exercises.
macro_rules! want { () => { "[(give me|random|give me random|worksheet of|a worksheet of|make a worksheet of|make me a worksheet of|create a worksheet of|worksheet with|a worksheet with|make a worksheet with|make me a worksheet with|make|make me|create|generate|write|show me|set me|i want|i need|can you give me|can i have|please give me|let me do|print|make me an|make a|make an|create a|create an|give me a set of|a set of|a sheet of|a page of|sheet of|page of|set of|list of|can you make|can you make me|some|give me some|show me some|i need some|i want some|can i have some|can you give me some|make some|make me some|do you have some|do you have any|can i get|can i get a|can i get some|let me try some|revision|warm up|a warm up of|some more|a few more)] " } }
macro_rules! work { () => { "(practice problems|practice questions|practice exercises|practise questions|practice|exercises|exercise|problems|problem|questions|question|sums|worksheet|worksheets|work sheet|exercise sheet|practice sheet|drill|drills|quiz|test|tasks|examples to solve|homework|sheet|maths practice|math practice|maths questions|math questions|maths problems|math problems|maths exercises|math exercises|maths worksheet|math worksheet|algebra problems|algebra questions|practice sheets|practice test|to solve|to do|to work out|to practice|to practise|problems to solve|equations to solve)" } }
/// For whom the sheet is, which changes nothing about it.
macro_rules! whom { () => { "for (kids|children|beginners|my son|my daughter|my child|my kids|my class|my pupils|my students|school|homework|adults)" } }
macro_rules! about { () => { "(for|on|about|with|in|of|to practice|to practise|using)" } }
macro_rules! key { () => { "(with answers|with solutions|with an answer key|with a key|with answer key|with key|and answers|and solutions|and the answers|with the answers)" } }

const ENTRIES: &[Entry] = &[
    // ---------- kinds ----------
    Entry::kind("ExerciseTopic", "a topic that there are exercises for, such as fractions or quadratic equations (ask: what can I practise)", sheet::is_topic).read(sheet::read_topic).samples(&[("fractions", "\"fractions\""), ("quadratic equations", "\"quadratic equations\""), ("times tables", "\"times tables\""), ("scientific notation", "\"standard form\"")]),
    Entry::kind("ExerciseLevel", "a level: easy, medium or hard, or mixed for a sheet that begins easy and ends hard", sheet::is_level).read(sheet::read_level).samples(&[("easy", "\"easy\""), ("hard", "\"hard\"")]),
    Entry::kind("ExerciseCount", "how many exercises, from 1 to 60", sheet::is_count).read(sheet::read_count).samples(&[("ten", "10"), ("20", "20"), ("a dozen", "12")]),
    Entry::layout("Exercise", "one exercise: its topic, level, sheet number and own number", |e| sheet::exercise_boxes(e).ok()).why(|e| sheet::exercise_boxes(e).err().map(String::from))
        .samples(&[("Exercise[\"fractions\", \"easy\", 1, 1]", "Exercise[\"fractions\", \"easy\", 1, 1]")]),
    Entry::layout("ExerciseSheet", "a sheet of exercises to print: its topic, level, number and how many exercises", |e| sheet::sheet_boxes(e).ok()).why(|e| sheet::sheet_boxes(e).err().map(String::from))
        .samples(&[("ExerciseSheet[\"fractions\", \"easy\", 1, 5]", "ExerciseSheet[\"fractions\", \"easy\", 1, 5]")]),
    Entry::kind("ExerciseOrSheet", "an exercise or a sheet of exercises", sheet::is_either)
        .samples(&[("Exercise[\"fractions\", \"easy\", 1, 1]", "Exercise[\"fractions\", \"easy\", 1, 1]"), ("ExerciseSheet[\"ratios\", \"mixed\", 4, 5]", "ExerciseSheet[\"ratios\", \"mixed\", 4, 5]")]),
    // ---------- sheets ----------
    Entry::run("Practice[topic: ExerciseTopic, count: ExerciseCount = 10, level: ExerciseLevel = \"mixed\", number: Integer = 1] -> ExerciseSheet", "a sheet of exercises about a topic; another number is another sheet, and the same number is always the same sheet", Exact, sheet::practice)
        .ask(&[
            concat!(want!(), "{topic} ", work!()),
            concat!(want!(), "{level} {topic} ", work!()),
            concat!(want!(), "{count} {topic} ", work!()),
            concat!(want!(), "{count} {level} {topic} ", work!()),
            concat!(want!(), work!(), " ", about!(), " {topic}"),
            concat!(want!(), "{level} ", work!(), " ", about!(), " {topic}"),
            concat!(want!(), "{count} ", work!(), " ", about!(), " {topic}"),
            concat!(want!(), "{count} {level} ", work!(), " ", about!(), " {topic}"),
            "(practice|practise|i want to practice|i want to practise|help me practice|help me practise|let me practice|let me practise|let's practice|let's practise|quiz me on|test me on|train|drill me on|i need to practice|i need to practise|to practice|to practise|i would like to practise|i would like to practice|i'd like to practise|i'd like to practice|how do i practise|how do i practice|how can i practise|how can i practice|how can i get better at|let me try|let me try some) {topic}",
            concat!("{level} {topic} ", work!(), " ", whom!()),
            // The level behind it
            concat!("{topic} ", work!(), " {level}"),
            concat!(want!(), "{level} ", work!(), " ", about!(), " {topic} ", whom!()),
            concat!(want!(), work!(), " ", about!(), " {topic} ", whom!()),
            concat!(want!(), "{topic} ", work!(), " ", whom!()),
            "(practise|practice) my {topic}",
        ])
        .laws(&["Length[ExercisesOf[Practice[topic, count, level, number]]] == count"])
        .examples(&[
            ("practice problems for quadratic equations", "ExerciseSheet[\"quadratic equations\", \"mixed\", 1, 10]"),
            ("ten fraction exercises", "ExerciseSheet[\"fractions\", \"mixed\", 1, 10]"),
            ("hard percentage questions", "ExerciseSheet[\"percentages\", \"hard\", 1, 10]"),
            ("give me 20 easy multiplication problems", "ExerciseSheet[\"multiplication\", \"easy\", 1, 20]"),
            ("times tables worksheet", "ExerciseSheet[\"times tables\", \"mixed\", 1, 10]"),
            ("quiz me on the chain rule", "ExerciseSheet[\"derivatives\", \"mixed\", 1, 10]"),
            ("I want to practise factoring", "ExerciseSheet[\"factoring\", \"mixed\", 1, 10]"),
            ("Practice[\"fractions\", 5, \"easy\", 7]", "ExerciseSheet[\"fractions\", \"easy\", 7, 5]"),
            ("Practice[\"fractions\", 100]", "refused"),
            ("practice the 7 times table", "ExerciseSheet[\"7 times table\", \"mixed\", 1, 10]"),
            ("make a worksheet of 20 multiplication problems", "ExerciseSheet[\"multiplication\", \"mixed\", 1, 20]"),
        ]),
    Entry::means("HardPractice[count: ExerciseCount, topic: ExerciseTopic] -> ExerciseSheet", "a sheet of hard exercises", "Practice[topic, count, \"hard\"]")
        .ask(&["[give me] {count} (hard|difficult|tricky|challenging) {topic}"]).examples(&[("10 hard integrals", "ExerciseSheet[\"integrals\", \"hard\", 1, 10]")]),
    Entry::means("EasyPractice[count: ExerciseCount, topic: ExerciseTopic] -> ExerciseSheet", "a sheet of easy exercises", "Practice[topic, count, \"easy\"]")
        .ask(&["[give me] {count} (easy|simple) {topic}"]).examples(&[("give me 5 easy derivatives", "ExerciseSheet[\"derivatives\", \"easy\", 1, 5]")]),
    Entry::kind("PracticeWish", "what somebody wants to practise, in a few words", |e| e.as_str().is_some_and(|t| !t.trim().is_empty())).read(|t| Some(quod_expr::Expr::str(t.trim())).filter(|_| (2..100).contains(&t.trim().len()) && sheet::read_topic(t).is_none() && !t.contains(['=', '"', '[']))).samples(&[("the periodic table", "\"the periodic table\""), ("multiplication up to 12", "\"multiplication up to 12\"")]),
    Entry::run("OtherPractice[about: PracticeWish] -> ExerciseSheet", "exercises by any name of a topic, or that there are none about it", Exact, sheet::missing).cite("the list of topics, src/make.rs")
        .ask(&["(practice|practise|i want to practice|i want to practise|i want to practice my|i want to practise my|quiz me on|test me on|drill me on) {about}", "(exercises|worksheet|worksheets|a worksheet|quiz|practice problems|practice questions|practice exercises) (on|about|for|of|with|) {about}", "(make|give|print|create) [me] [a] (worksheet|quiz|test) (on|about|for|of|with|) {about}", "mental {about} test", "random {about}", "problems with {about}"])
        .examples(&[("test me on the periodic table", "refused There are no exercises about"), ("OtherPractice[\"surds\"]", "ExerciseSheet[\"roots\", \"mixed\", 1, 10]"), ("practice 13 times table", "refused from 2 to 12"), ("practice problems pythagoras", "ExerciseSheet[\"Pythagoras\", \"mixed\", 1, 10]"), ("make a worksheet of 20 multiplication problems up to 12", "refused cannot be asked for")]),
    Entry::kind("OwnTask", "an exercise from elsewhere: solving 3x - 7 = 2x + 5", |e| e.as_str().is_some_and(|t| !t.trim().is_empty())).read(|t| Some(quod_expr::Expr::str(t.trim())).filter(|_| t.bytes().any(|b| b.is_ascii_digit()) && t.len() < 200)).samples(&[("solving 3x = 5", "\"solving 3x = 5\"")]),
    Entry::planned("OwnHint[task: OwnTask] -> Any", "a hint for a task of your own; type the task itself, such as \"solve 3x - 7 = 2x + 5\", and its answer comes with the steps")
        .ask(&["[give me] [a] hint (for|on|with|to|how to) {task}", "hint {task}"]),
    Entry::run("PracticeWithAnswers[topic: ExerciseTopic, count: ExerciseCount = 10, level: ExerciseLevel = \"mixed\", number: Integer = 1] -> Any", "a sheet of exercises with the answers below it", Exact, sheet::with_answers)
        .ask(&[
            concat!(want!(), "{topic} ", work!(), " ", key!()),
            concat!(want!(), "{level} {topic} ", work!(), " ", key!()),
            concat!(want!(), "{count} {topic} ", work!(), " ", key!()),
            concat!(want!(), "{count} {level} {topic} ", work!(), " ", key!()),
            concat!(want!(), work!(), " ", about!(), " {topic} ", key!()),
            concat!(want!(), "{level} ", work!(), " ", about!(), " {topic} ", key!()),
            concat!(want!(), "{count} ", work!(), " ", about!(), " {topic} ", key!()),
            concat!(want!(), "{count} {level} ", work!(), " ", about!(), " {topic} ", key!()),
        ])
        .laws(&["PracticeWithAnswers[topic, count, level, number][[1, 1]] == Practice[topic, count, level, number]"])
        .examples(&[
            ("ten fraction exercises with answers", "PracticeWithAnswers[\"fractions\", 10]"),
            ("quadratic equations worksheet with answers", "PracticeWithAnswers[\"quadratic equations\"]"),
            ("5 easy exercises on fractions with a key", "PracticeWithAnswers[\"fractions\", 5, \"easy\"]"),
        ]),
    Entry::run("PracticeTopics[] -> List", "the topics there are exercises for", Exact, sheet::topics)
        .ask(&["what can i practise", "(what|which) (topics|subjects|exercises|things) (can i practice|can i practise|are there to practice|are there to practise|do you have|are there|do you have exercises for|are there exercises for)", "what can i (practice|practise)", "(practice|exercise) topics", "[(ten|some|more|give me some|give me ten)] (exercises|worksheets|practice problems|practice questions|practice exercises)", "[(some|give me some|easy|hard|ten|i need)] (math|maths|mathematics) (practice|exercises|questions|problems|worksheets|worksheet|quiz|test|drills)", "(something|anything) to (practice|practise)", "what kind of [(math|maths)] (problems|questions|exercises|sheets|worksheets) (can you make|do you have|are there)", "(list|show) [me] [all] [the] (practice|exercise) topics"])
        .laws(&["Length[Union[PracticeTopics[]]] == 36"])
        .examples(&[("Length[PracticeTopics[]]", "36"), ("First[PracticeTopics[]]", "\"times tables\""), ("MemberQ[PracticeTopics[], \"Pythagoras\"]", "True")]),
    Entry::run("ExercisesOf[sheet: ExerciseSheet] -> List", "the exercises of a sheet, one by one", Exact, sheet::exercises_of)
        .laws(&["Length[ExercisesOf[sheet]] == sheet[[4]]"])
        .examples(&[("ExercisesOf[ExerciseSheet[\"fractions\", \"easy\", 1, 2]]", "{Exercise[\"fractions\", \"easy\", 1, 1], Exercise[\"fractions\", \"easy\", 1, 2]}")]),
    Entry::run("AnswerKey[sheet: ExerciseSheet] -> Any", "the answers to a sheet, by number", Exact, sheet::answer_key)
        .laws(&["Length[AnswerKey[sheet][[1]]] == sheet[[4]]"])
        .examples(&[("AnswerKey[ExerciseSheet[\"times tables\", \"easy\", 1, 3]]", "Grid[{{\"1.\", \"45\"}, {\"2.\", \"27\"}, {\"3.\", \"18\"}}]")]),
    Entry::run("MarkSheet[sheet: ExerciseSheet, answers: List] -> Any", "how many of these answers are right, and what is wrong with the others", Exact, sheet::mark)
        .laws(&["Length[MarkSheet[sheet, answers][[1, 2, 1]]] == sheet[[4]]"])
        .examples(&[("MarkSheet[ExerciseSheet[\"times tables\", \"easy\", 1, 3], {\"45\", \"28\"}]", "Column[{Style[\"1 of 3 right\", Bold], Grid[{{\"1.\", \"45\", \"Right.\"}, {\"2.\", \"28\", \"Not right. I read this as 28.\"}, {\"3.\", \"\", \"No answer.\"}}]}]")]),
    // ---------- one exercise ----------
    Entry::run("OneExercise[topic: ExerciseTopic, level: ExerciseLevel = \"medium\", number: Integer = 1] -> Exercise", "a single exercise; another number is another one", Exact, sheet::single)
        .ask(&[
            "[(give me|show me|make|make me|set me|i want|ask me)] (a|an|one|a single|one single) {topic} (exercise|problem|question|sum|task|example to solve|to solve|to do)",
            "[(give me|show me|make|make me|set me|i want|ask me)] (a|an|one|a single|one single) {level} {topic} (exercise|problem|question|sum|task|example to solve|to solve|to do)",
            "[(give me|show me|make|make me|set me|i want|ask me)] (a|an|one|a single) (exercise|problem|question|task) (for|on|about|with|in) {topic}",
            "[(give me|show me|make|make me|set me|i want|ask me)] (a|an|one|a single) {level} (exercise|problem|question|task) (for|on|about|with|in) {topic}",
        ])
        .laws(&["CheckExercise[OneExercise[topic, level, number], SolutionOf[OneExercise[topic, level, number]]] == \"Right.\""])
        .examples(&[
            ("give me a quadratic equation to solve", "Exercise[\"quadratic equations\", \"medium\", 1, 1]"),
            ("a hard question on percentages", "Exercise[\"percentages\", \"hard\", 1, 1]"),
            ("OneExercise[\"fractions\", \"easy\", 3]", "Exercise[\"fractions\", \"easy\", 1, 3]"),
            ("OneExercise[\"fractions\", \"mixed\"]", "refused The level is"),
        ]),
    Entry::run("CheckExercise[exercise: Exercise, answer: Any] -> Text", "whether an answer is right, and whether it is in the form that was asked for", Exact, sheet::check)
        .laws(&["CheckExercise[exercise, SolutionOf[exercise]] == \"Right.\""])
        .examples(&[
            ("CheckExercise[Exercise[\"quadratic equations\", \"easy\", 1, 1], \"x = 4 or x = 2\"]", "\"Right.\""),
            ("CheckExercise[Exercise[\"quadratic equations\", \"easy\", 1, 1], \"2\"]", "\"x = 2 is right, and there is another solution.\""),
            ("CheckExercise[Exercise[\"quadratic equations\", \"easy\", 1, 1], \"x = 3\"]", "\"Not right: with x = 3 the two sides are not equal.\""),
            ("CheckExercise[Exercise[\"simplifying fractions\", \"easy\", 1, 1], \"2/4\"]", "\"The value is right. The fraction can still be simplified.\""),
            ("CheckExercise[Exercise[\"simplifying fractions\", \"easy\", 1, 1], \"0.5\"]", "\"The value is right. Write it as a fraction in lowest terms.\""),
            ("CheckExercise[Exercise[\"derivatives\", \"easy\", 1, 1], \"6 + 20x³\"]", "\"Right.\""),
        ]),
    Entry::run("HintFor[exercise: Exercise, number: Integer = 1] -> Text", "a hint that does not give the answer away; the next number is the next hint", Exact, sheet::hint)
        .laws(&["StringLength[HintFor[exercise, 1]] > 9"])
        .examples(&[("HintFor[Exercise[\"fractions\", \"medium\", 1, 1]]", "\"Which number is a multiple of both denominators?\""), ("HintFor[Exercise[\"fractions\", \"medium\", 1, 1], 9]", "refused SolutionOf shows the whole way")]),
    Entry::run("SolutionOf[exercise: Exercise] -> Text", "the answer to an exercise with every step that leads to it", Exact, sheet::solution)
        .laws(&["CheckExercise[exercise, SolutionOf[exercise]] == \"Right.\""])
        .examples(&[
            ("SolutionOf[Exercise[\"quadratic equations\", \"medium\", 1, 1]]", "\"x = 4 or x = 8\""),
            ("SolutionOf[Exercise[\"fractions\", \"medium\", 1, 1]]", "\"11/30\""),
            ("SolutionOf[Exercise[\"linear equations\", \"medium\", 1, 1]]", "\"x = −4\""),
            ("SolutionOf[Exercise[\"derivatives\", \"hard\", 1, 1]]", "\"ln(x) + 1\""),
            ("SolutionOf[Exercise[\"multiplying fractions\", \"hard\", 1, 4]]", "\"14/15\""),
            ("SolutionOf[Exercise[\"standard form\", \"hard\", 1, 1]]", "\"2.6 × 10⁶\""),
            ("SolutionOf[Exercise[\"roots\", \"medium\", 1, 1]]", "\"10√3\""),
            ("SolutionOf[Exercise[\"ratios\", \"easy\", 1, 1]]", "\"1:6\""),
            ("SolutionOf[Exercise[\"factoring\", \"hard\", 1, 1]]", "\"2(x + 4)(x − 3)\""),
            ("SolutionOf[Exercise[\"division\", \"hard\", 1, 1]]", "\"49 remainder 4\""),
            ("SolutionOf[Exercise[\"decimals\", \"easy\", 1, 1]]", "\"47.2\""),
            ("SolutionOf[Exercise[\"common factors and multiples\", \"easy\", 1, 1]]", "\"5\""),
            ("SolutionOf[Exercise[\"averages\", \"medium\", 1, 1]]", "\"16\""),
            ("SolutionOf[Exercise[\"percentages\", \"hard\", 1, 2]]", "\"60%\""),
            ("SolutionOf[Exercise[\"negative numbers\", \"hard\", 1, 2]]", "\"5\""),
            ("SolutionOf[Exercise[\"integrals\", \"medium\", 1, 2]]", "\"99\""),
            ("SolutionOf[Exercise[\"averages\", \"hard\", 1, 3]]", "\"23.5\""),
            ("SolutionOf[Exercise[\"factoring\", \"hard\", 1, 4]]", "\"(3x + 2)(x + 5)\""),
            ("SolutionOf[Exercise[\"powers\", \"hard\", 1, 8]]", "\"4m⁸\""),
            ("SolutionOf[Exercise[\"times tables\", \"easy\", 1, 1]]", "\"45\""),
            ("SolutionOf[Exercise[\"subtraction\", \"easy\", 1, 1]]", "\"17\""),
            ("SolutionOf[Exercise[\"slopes and lines\", \"medium\", 1, 1]]", "\"y = 7x + 2\""),
            ("SolutionOf[Exercise[\"rounding\", \"easy\", 1, 1]]", "\"6900\""),
            ("SolutionOf[Exercise[\"roots\", \"hard\", 1, 1]]", "\"−11 + 3√7\""),
            ("SolutionOf[Exercise[\"ratios\", \"medium\", 1, 1]]", "\"9\""),
            ("SolutionOf[Exercise[\"powers\", \"hard\", 1, 1]]", "\"x⁵\""),
            ("SolutionOf[Exercise[\"percentages\", \"easy\", 1, 1]]", "\"60\""),
            ("SolutionOf[Exercise[\"order of operations\", \"hard\", 1, 1]]", "\"28\""),
            ("SolutionOf[Exercise[\"linear equations\", \"hard\", 1, 1]]", "\"x = −6\""),
            ("SolutionOf[Exercise[\"like terms\", \"easy\", 1, 1]]", "\"10x + 3\""),
            ("SolutionOf[Exercise[\"integrals\", \"medium\", 1, 1]]", "\"5sin(3x) + C\""),
            ("SolutionOf[Exercise[\"integrals\", \"hard\", 1, 1]]", "\"5(sin(x) − x cos(x)) + C\""),
            ("SolutionOf[Exercise[\"inequalities\", \"hard\", 1, 1]]", "\"x < −10\""),
            ("SolutionOf[Exercise[\"expanding brackets\", \"easy\", 1, 1]]", "\"12x + 20\""),
            ("SolutionOf[Exercise[\"division\", \"easy\", 1, 1]]", "\"8\""),
            ("SolutionOf[Exercise[\"division\", \"medium\", 1, 1]]", "\"56\""),
            ("SolutionOf[Exercise[\"decimals\", \"hard\", 1, 1]]", "\"6.7\""),
            ("SolutionOf[Exercise[\"common factors and multiples\", \"medium\", 1, 1]]", "\"105\""),
            ("SolutionOf[Exercise[\"averages\", \"hard\", 1, 1]]", "\"84\""),
            ("SolutionOf[Exercise[\"area and perimeter\", \"medium\", 1, 1]]", "\"112\""),
            ("SolutionOf[Exercise[\"area and perimeter\", \"hard\", 1, 1]]", "\"28π\""),
            ("SolutionOf[Exercise[\"addition\", \"easy\", 1, 1]]", "\"70\""),
            ("SolutionOf[Exercise[\"Pythagoras\", \"easy\", 1, 1]]", "\"104\""),
            ("SolutionOf[Exercise[\"Pythagoras\", \"medium\", 1, 1]]", "\"80\""),
            ("SolutionOf[Exercise[\"subtraction\", \"easy\", 1, 2]]", "\"7\""),
            ("SolutionOf[Exercise[\"roots\", \"medium\", 1, 2]]", "\"2√30\""),
            ("SolutionOf[Exercise[\"roots\", \"hard\", 1, 2]]", "\"2√3\""),
            ("SolutionOf[Exercise[\"order of operations\", \"medium\", 1, 2]]", "\"2\""),
            ("SolutionOf[Exercise[\"fractions, decimals and percentages\", \"hard\", 1, 2]]", "\"49/80\""),
            ("SolutionOf[Exercise[\"expanding brackets\", \"hard\", 1, 2]]", "\"4x² − 4x + 1\""),
            ("SolutionOf[Exercise[\"decimals\", \"medium\", 1, 2]]", "\"16.03\""),
            ("SolutionOf[Exercise[\"powers\", \"hard\", 1, 3]]", "\"1/2\""),
            ("SolutionOf[Exercise[\"7 times table\", \"hard\", 1, 1]]", "\"5\""), ("SolutionOf[Exercise[\"times tables\", \"easy\", 1, 5]]", "\"6\""),
            ("SolutionOf[Exercise[\"integrals\", \"hard\", 1, 5]]", "\"ln(x² + 7) + C\""),
            ("SolutionOf[Exercise[\"factoring\", \"medium\", 1, 5]]", "\"(x + 8)(x − 8)\""),
            ("SolutionOf[Exercise[\"multiplication\", \"medium\", 1, 8]]", "\"2440\""),
            ("SolutionOf[Exercise[\"averages\", \"easy\", 1, 11]]", "\"9\""),
        ]),
    Entry::run("AnotherOne[exercise: ExerciseOrSheet = %] -> Any", "the next exercise like this one, or another sheet like this one", Exact, sheet::another)
        .ask(&["[(give me|show me)] (another|one more) (one|exercise|sheet|worksheet|problem|question) [(like this|like that|like it|like the last one|please)]", "(another like|one more like|more like) (this|that|these|those)", "(next|the next) (exercise|sheet|worksheet)"])
        .laws(&["AnotherOne[exercise][[1]] == exercise[[1]]"])
        .examples(&[("AnotherOne[Exercise[\"fractions\", \"easy\", 1, 1]]", "Exercise[\"fractions\", \"easy\", 1, 2]"), ("AnotherOne[ExerciseSheet[\"fractions\", \"easy\", 1, 10]]", "ExerciseSheet[\"fractions\", \"easy\", 2, 10]")]),
    Entry::run("HarderOne[exercise: ExerciseOrSheet = %] -> Any", "the same on the next level", Exact, sheet::harder)
        .ask(&["[(give me|show me)] [a] harder (one|exercise|sheet|worksheet|problem|question|ones|exercises|problems|questions) [(like this|please)]", "(make it|something) harder"])
        .laws(&["HarderOne[exercise][[1]] == exercise[[1]]"])
        .examples(&[("HarderOne[Exercise[\"fractions\", \"easy\", 1, 1]]", "Exercise[\"fractions\", \"medium\", 1, 1]"), ("HarderOne[Exercise[\"fractions\", \"hard\", 1, 1]]", "refused hardest level")]),
    Entry::planned("MixedPractice[topics: List = {}] -> ExerciseSheet", "one sheet about several topics is not made yet; make a sheet for each topic")
        .ask(&["(mixed|revision|review) (practice|exercises|worksheet|problems|questions)"]),
    Entry::planned("YearPractice[year: Integer = 0] -> ExerciseSheet", "the exercises are sorted by topic, not by school year; ask: what can I practise")
        .ask(&["(math|maths|mathematics) (worksheet|worksheets|exercises|problems|questions|practice) for (grade|year|class|form) {year}", "(grade|year|class) {year} (math|maths|mathematics) (worksheet|worksheets|exercises|problems|questions|practice)", "exercises for (grade|year|class) {year}", "(ks1|ks2|ks3|ks4|gcse|a level|sat|primary school|middle school|high school) (math|maths) (worksheet|worksheets|exercises|problems|questions|practice)"]),
    Entry::planned("WordProblems[topic: ExerciseTopic] -> ExerciseSheet", "word problems are not made yet; the exercises about percentages, ratios and area have some in words")
        .ask(&["word problems (for|on|about|with) {topic}", "{topic} word problems"]),
    Entry::planned("GuidedSolution[exercise: Exercise] -> Any", "working through an exercise step by step, with each step checked, is not built yet; HintFor gives the hint for a step"),
    // ---------- the rules of the steps, with a hint each ----------
    Entry::rule("CountInSteps", "count up in steps of one of the numbers", "a_ b_", "c").hint("Count up in steps of the smaller number"),
    Entry::rule("MultiplyInParts", "split one number and multiply both parts", "a_ (b_ + c_)", "a b + a c").hint("Split the larger number into a round one and the rest"),
    Entry::rule("AddByPlace", "add the round parts and the rest apart", "a_ + b_", "c + d").hint("Add the large round parts first"),
    Entry::rule("CountUp", "count up from the smaller number to the larger one", "a_ - b_", "c").hint("How far is it from the smaller number to the larger one?"),
    Entry::rule("TakeAwayInParts", "take away the round part first and then the rest", "a_ - (b_ + c_)", "a - b - c").hint("Split what you take away into a round part and the rest"),
    Entry::rule("TenTimes", "multiply without the 0 at the end", "a_ b_", "c").hint("Leave the 0 at the end out for now"),
    Entry::rule("DivideInParts", "split the number into parts that can be divided", "(a_ + b_)/c_", "a/c + b/c").hint("Which round multiple of the divisor lies below the number?"),
    Entry::rule("AskBackwards", "a division asks what the divisor has to be multiplied by", "a_/b_", "c").hint("What times the divisor gives the number?"),
    Entry::rule("LargestMultiple", "the largest multiple of the divisor that fits", "a_ b_", "c").hint("How many times does the divisor fit into the number?"),
    Entry::rule("WhatIsLeft", "what is left is the remainder", "a_ - b_", "r").hint("Take the multiple away. What is left?"),
    Entry::rule("SignOfProduct", "equal signs give plus, different signs give minus", "(-a_) b_", "-a b").hint("Multiply or divide without the signs first. Are the two signs equal?"),
    Entry::rule("SignsMeet", "adding a negative number takes away, and taking one away adds", "a_ - (-b_)", "a + b").hint("Which single sign stands for the two that meet?"),
    Entry::rule("BracketsFirst", "what stands in brackets comes first", "(a_ + b_) c_", "d c").hint("Start inside the brackets"),
    Entry::rule("LeftToRight", "times and divided by are worked out from the left to the right", "a_/b_ c_", "(a/b) c").hint("Times and divided by have the same rank. Start at the left"),
    Entry::rule("NextDigitDecides", "the digit behind the last one that stays decides: from 5 on it is rounded up", "a_", "b").hint("Look only at the digit behind the last one that stays"),
    Entry::rule("LineUpPoints", "write the numbers so that the points stand below each other", "a_ + b_", "c").hint("Write the numbers below each other, point below point"),
    Entry::rule("WithoutPoints", "multiply as if there were no points", "a_ b_", "c").hint("Forget the points for a moment"),
    Entry::rule("PutPointBack", "the result has as many decimal places as the two numbers together", "a_", "b").hint("Count the decimal places of both numbers together"),
    Entry::rule("WholeDivisor", "move the point in both numbers until the divisor is whole", "a_/b_", "(10 a)/(10 b)").hint("Multiply both numbers by 10"),
    Entry::rule("LargestSharedDivisor", "the largest number that divides both", "GCD[a_, b_]", "c").hint("Which number divides both of them?"),
    Entry::rule("CancelFraction", "divide the top and the bottom by the same number", "(a_ c_)/(b_ c_)", "a/b").hint("Which number divides the top and the bottom?"),
    Entry::rule("CommonDenominator", "write both fractions with the same denominator", "a_/b_ + c_/d_", "(a d)/(b d) + (c b)/(b d)").hint("Which number is a multiple of both denominators?"),
    Entry::rule("AddNumerators", "the denominator stays, and only the tops are added or taken away", "a_/c_ + b_/c_", "(a + b)/c").hint("The denominators are equal. What happens to the tops?"),
    Entry::rule("MixedToTopHeavy", "write a mixed number as one fraction", "w_ + a_/b_", "(w b + a)/b").hint("Turn the mixed numbers into plain fractions first"),
    Entry::rule("FlipDivisor", "dividing by a fraction is multiplying by it turned over", "a_/(b_/c_)", "a c/b").hint("Turn the second fraction over"),
    Entry::rule("MultiplyAcross", "top times top and bottom times bottom", "(a_/b_) (c_/d_)", "(a c)/(b d)").hint("Multiply the tops, and then the bottoms"),
    Entry::rule("ReadPlaces", "the decimal places are tenths, hundredths, thousandths", "a_", "b/c").hint("What does the last decimal place stand for?"),
    Entry::rule("TimesHundred", "times 100 makes a percentage", "a_", "100 a").hint("What part of 100 is it?"),
    Entry::rule("PercentIsHundredth", "percent means out of a hundred", "p_", "p/100").hint("Write the percentage as a fraction with 100 below"),
    Entry::rule("PartOfWhole", "the part divided by the whole", "a_/b_", "c").hint("Which number is the whole? Divide by it"),
    Entry::rule("DivideAllParts", "divide all parts of the ratio by the same number", "a_/b_", "c/d").hint("Divide both numbers by the same one"),
    Entry::rule("OnePartFirst", "find out how much one part is", "a_/b_", "c").hint("How much is one part?"),
    Entry::rule("AddExponents", "multiplying powers of the same base adds the exponents", "x^a_ x^b_", "x^(a + b)").hint("Write the powers out. How many factors are there together?"),
    Entry::rule("SubtractExponents", "dividing powers of the same base subtracts the exponents", "x^a_/x^b_", "x^(a - b)").hint("How many factors cancel?"),
    Entry::rule("MultiplyExponents", "a power of a power multiplies the exponents", "(x^a_)^b_", "x^(a b)").hint("How often is the inner power there?"),
    Entry::rule("PowerOfEach", "a power of a product is the product of the powers", "(a_ b_)^n_", "a^n b^n").hint("Every factor in the brackets takes the power"),
    Entry::rule("RootFirst", "the number below the line of the exponent is a root", "a_^(1/n_)", "b").hint("What does the lower number of the exponent stand for? Do that first"),
    Entry::rule("MoveThePoint", "move the decimal point; each place is a factor of 10", "a_", "b 10^n").hint("How many places does the point have to move?"),
    Entry::rule("SplitIntoPrimes", "write both numbers as products of prime numbers", "a_", "p q").hint("Split both numbers into prime numbers"),
    Entry::rule("SharedPrimes", "multiply the primes that both have", "GCD[a_, b_]", "c").hint("Which primes do both of them have?"),
    Entry::rule("AllPrimes", "multiply every prime as often as the number that has it most", "LCM[a_, b_]", "c").hint("Take every prime as often as it occurs in one of them"),
    Entry::rule("SortTerms", "put what is alike side by side", "a_ + b_ + c_", "a + c + b").hint("Which terms have the same letter with the same power?"),
    Entry::rule("CollectTerms", "add what is alike", "a_ x + b_ x", "(a + b) x").hint("Add only what is alike"),
    Entry::rule("EachInBrackets", "multiply each term in the brackets", "a_ (b_ + c_)", "a b + a c").hint("The factor in front belongs to every term in the brackets"),
    Entry::rule("EachWithEach", "multiply each term of one bracket with each of the other", "(a_ + b_) (c_ + d_)", "a c + a d + b c + b d").hint("There are four products"),
    Entry::rule("SquareOfSum", "(a + b)^2 is a^2 + 2 a b + b^2", "(a_ + b_)^2", "a^2 + 2 a b + b^2").hint("A square is the bracket times itself. Do not forget the middle term"),
    Entry::rule("TakeOutShared", "take the common factor out", "a_ b_ + a_ c_", "a (b + c)").hint("Which number divides every term?"),
    Entry::rule("FindTwoNumbers", "find two numbers with this sum and this product", "{s_, p_}", "{a, b}").hint("Which two numbers have this product? One pair has the right sum"),
    Entry::rule("WriteAsBrackets", "the two numbers go into the brackets", "x^2 + (a_ + b_) x + a_ b_", "(x + a) (x + b)").hint("Put the two numbers behind the two letters"),
    Entry::rule("DifferenceOfSquares", "a^2 - b^2 is (a + b)(a - b)", "a_^2 - b_^2", "(a + b) (a - b)").hint("It is one square less another"),
    Entry::rule("SplitMiddle", "split the middle term into these two", "(a_ + b_) x", "a x + b x").hint("Write the middle term as a sum of the two you have found"),
    Entry::rule("FactorByGrouping", "take the common bracket out", "a_ c_ + b_ c_", "(a + b) c").hint("Take a factor out of the first two terms and of the last two"),
    Entry::rule("SameOnBothSides", "do the same on both sides: add it or take it away", "a_ + b_ == c_", "a == c - b").hint("What disturbs the letter? Take it away on both sides"),
    Entry::rule("DivideBothSides", "divide both sides by the number before the letter", "a_ x == b_", "x == b/a").hint("Which number stands before the letter? Divide by it"),
    Entry::rule("MultiplyBothSides", "multiply both sides by what stands below the line", "x/a_ == b_", "x == a b").hint("Get rid of the fraction first"),
    Entry::rule("TurnTheSign", "dividing by a negative number turns the sign of an inequality around", "-a_ x < b_", "x > -b/a").hint("You divide by a negative number. What happens to the sign?"),
    Entry::rule("SquareInside", "take a square number out of the root", "Sqrt[a_^2 b_]", "a Sqrt[b]").hint("Which square number, 4, 9, 16, 25, divides the number in the root?"),
    Entry::rule("RootsTogether", "a product of roots is the root of the product", "Sqrt[a_] Sqrt[b_]", "Sqrt[a b]").hint("Write both under one root"),
    Entry::rule("RootOutOfDenominator", "multiply the top and the bottom by the root", "a_/Sqrt[b_]", "a Sqrt[b]/b").hint("Multiply the top and the bottom by the same root"),
    Entry::rule("PutInPoint", "put one of the points in", "y == m_ x + b", "b == c").hint("The slope is known. Which b makes the line go through a point?"),
    Entry::rule("Pythagoras", "the square of the hypotenuse is the sum of the squares of the legs", "a_^2 + b_^2", "c^2").hint("a^2 + b^2 = c^2, and c is the longest side"),
    Entry::rule("PythagorasBack", "the square of a leg is the square of the hypotenuse less the square of the other leg", "c_^2 - a_^2", "b^2").hint("The hypotenuse is known. Which square has to be taken away?"),
    Entry::rule("AreaFormula", "put the lengths into the formula of the area", "a_ b_", "c").hint("Which formula belongs to this shape?"),
    Entry::rule("AllSides", "go around the shape once and add the lengths", "2 a_ + 2 b_", "c").hint("Go around the shape once"),
    Entry::rule("SumOfAll", "add all the numbers", "a_ + b_", "s").hint("Add all the numbers first"),
    Entry::rule("DivideByCount", "divide by how many there are", "s_/n_", "m").hint("How many numbers are there?"),
    Entry::rule("SortThem", "put the numbers in order", "v_", "Sort[v]").hint("Put the numbers in order first"),
    Entry::rule("MiddleOne", "the median is the one in the middle", "v_", "Median[v]").hint("Which one stands in the middle?"),
    Entry::rule("MiddleTwo", "two stand in the middle, and the median lies halfway between them", "(a_ + b_)/2", "m").hint("Two numbers stand in the middle"),
    Entry::rule("TotalFromMean", "the mean times how many there are is their sum", "m_ n_", "s").hint("What do all of them add up to?"),
    Entry::rule("PowerRuleBack", "the exponent grows by 1, and the term is divided by it", "x^n_", "x^(n + 1)/(n + 1)").hint("Which function has this derivative? The exponent grows by 1"),
    Entry::rule("PutInEnds", "the value at the upper end less the one at the lower end", "f_", "f(b) - f(a)").hint("Put both ends in and take one away from the other"),
    Entry::rule("ReverseChain", "the chain rule backwards: divide by the inner derivative", "f_", "F").hint("What is the derivative of the inner part? Divide by it"),
    Entry::rule("ByParts", "integration by parts: the integral of u v' is u v less the integral of u' v", "u_ dv_", "u v - w").hint("One factor becomes simpler when you differentiate it"),
    Entry::rule("TopIsDerivative", "the top is the derivative of the bottom, so it is a logarithm", "f_/g_", "Log[g]").hint("Compare the top with the derivative of the bottom"),
];
pub const AREA: Area = Area::new("practice", "Exercises", ENTRIES);
