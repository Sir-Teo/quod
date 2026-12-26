//! Lessons: twenty sheets with a word of explanation, tasks that are tried first, hints, and answers at the end; notes for the teacher,
//! the same on paper and as a notebook, and a report about the notebooks that a class hands in.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Sourced}, Entry};
use quod_expr::Expr;
mod judge;
mod lesson;
mod sheets;
use lesson::*;

const OWN: &str = "src/sheets.txt, written for Quod; every answer is worked out again by the engine";
const LANGUAGES: [&str; 14] = ["german", "french", "spanish", "italian", "portuguese", "dutch", "polish", "turkish", "russian", "ukrainian", "arabic", "chinese", "japanese", "hindi"];

pub const AREA: Area = Area::new("lessons", "Lessons and work sheets", &[
    Entry::kind("LessonTopic", "one of twenty lessons, or fractions, algebra, geometry: which lessons are there", is_topic).read(|t| named(t).map(Expr::str)).samples(&[("percentages", "\"percentages\""), ("quadratics", "\"quadratic equations\""), ("the Pythagorean theorem", "\"pythagoras\"")]),
    Entry::kind("SchoolGrade", "a grade at school, counted from the first year on", |e| e.is_sym("Automatic") || e.as_i64().is_some_and(|g| (1..=13).contains(&g))).read(|t| t.trim().parse::<i64>().ok().filter(|g| (1..=13).contains(g)).map(Expr::from)).samples(&[("7", "7"), ("5", "5")]),
    Entry::run("Lesson[topic: LessonTopic, grade: SchoolGrade = Automatic] -> DynamicModule", "a lesson to work with: a short explanation, tasks to try first, two hints each, and the answer at the end", Exact, lesson).cite(OWN)
        .ask(&["(lesson|lessons|tutorial|course) (on|about|in|for) {topic} [(for|in) (grade|class|year) {grade}]", "(math|maths|short|interactive|little|mini) lesson (on|about) {topic}", "{topic} (lesson|tutorial|course) [(for|in) (grade|class|year) {grade}]",
            "(sheet|worksheet) (on|about|for|with) {topic} (for|in) (grade|class|year) {grade}", "{topic} (sheet|worksheet) (for|in) (grade|class|year) {grade}", "(grade|year|class) {grade} (sheet|worksheet|lesson) (on|about|for|with) {topic}",
            "(teach|teach me|teach me about|learn|learn about|to learn|to learn about|i would like to learn|i'd like to learn|help me learn|help me understand|help me with|i need help with|need help with|i do not understand|i don't understand|let me learn|introduce me to) {topic}"])
        .examples(&[("lesson on quadratic equations", "Lesson[\"quadratic equations\"]"), ("sheet about fractions for grade 7", "Lesson[\"adding fractions\"]"), ("teach me percentages", "Lesson[\"percentages\"]"), ("grade 5 worksheet on decimals", "Lesson[\"decimals\"]"), ("I don't understand negative numbers", "Lesson[\"negative numbers\"]"), ("a pythagoras lesson", "Lesson[\"pythagoras\"]"), ("Lesson[\"calculus\"]", "refused"),
            ("Length[ControlReplay[Lesson[\"adding fractions\"], {}]]", "1"), ("Lesson[\"fractions\", 4]", "Lesson[\"equal fractions\"]")]),
    Entry::run("LessonMark[topic: LessonTopic, task: Integer, typed: Text = \"\", help: Integer = 0] -> Any", "whether an answer to a task of a lesson is right, what a common slip was, and the hints that were asked for", Exact, mark).cite(OWN)
        .examples(&[("LessonMark[\"adding fractions\", 2, \"5/6\"]", "\"Right.\""), ("LessonMark[\"adding fractions\", 2, \"10/12\"]", "\"The value is right. The fraction can still be simplified.\""), ("StringContainsQ[LessonMark[\"adding fractions\", 2, \"2/5\"], \"less than 1/2\"]", "True"), ("LessonMark[\"adding fractions\", 2]", "\"\""), ("LessonMark[\"adding fractions\", 2, \"\", 1]", "\"Hint 1: Which number is in the 2 times table and in the 3 times table?\""),
            ("Last[LessonMark[\"adding fractions\", 2, \"1/9\", 3][[1]]]", "\"Answer: 5/6. 3/6 + 2/6 = 5/6.\""), ("Last[LessonMark[\"adding fractions\", 2, \"\", 3][[1]]]", "\"Write something first, even a guess. Then the answer opens.\""),
            ("LessonMark[\"quadratic equations\", 3, \"x = -2 or x = -3\"]", "\"Right.\""), ("LessonMark[\"quadratic equations\", 1, \"7\"]", "\"That is right, and there is another solution.\""), ("LessonMark[\"quadratic equations\", 1, \"±7\"]", "\"Right.\""), ("LessonMark[\"quadratic equations\", 2, \"(3+x)(x+2)\"]", "\"Right.\""), ("LessonMark[\"quadratic equations\", 2, \"x^2+5x+6\"]", "\"That is the same, but still a sum. Write it as a product of brackets.\""),
            ("LessonMark[\"division\", 1, \"7 r 3\"]", "\"Right.\""), ("LessonMark[\"decimals\", 2, \"3,67\"]", "\"Right.\""), ("LessonMark[\"circles\", 2, \"31.42 cm\"]", "\"Right.\""), ("LessonMark[\"circles\", 2, \"31\"]", "\"Close. Round it to 1 place, and use 3.1416 if there is a \u{3c0} in it.\""), ("LessonMark[\"decimals\", 2, \"banana\"]", "\"This cannot be read here, so it is not marked. Write one number, such as 7, 3/4 or 2.5\""), ("LessonMark[\"division\", 5, \"Wednesday\"]", "\"Right.\""), ("LessonMark[\"decimals\", 9]", "refused tasks 1 to 5")]),
    Entry::run("LessonTry[topic: LessonTopic, task: Integer, typed: Text = \"\"] -> Text", "an answer to a task of a lesson in a cell of a notebook, and whether it is right", Exact, attempt).cite(OWN)
        .examples(&[("LessonTry[\"percentages\", 1, \"15\"]", "\"Right.\""), ("LessonTry[\"percentages\", 1, \"\"]", "\"Write your answer between the last two quotes.\""), ("LessonTry[\"percentages\", 1, \"20\"]", "\"Not yet. 30 % of 50 is not 50 \u{2212} 30. 10 % are 5.\"")]),
    Entry::run("LessonHint[topic: LessonTopic, task: Integer, number: Integer = 1] -> Text", "a hint for a task of a lesson: 1 is the first one, 2 says more", Exact, hint).cite(OWN)
        .ask(&["hint for task {task} (of|in|from) [the lesson on] {topic}"])
        .examples(&[("hint for task 2 of adding fractions", "\"Which number is in the 2 times table and in the 3 times table?\""), ("LessonHint[\"adding fractions\", 2, 3]", "refused 2 hints")]),
    Entry::run("LessonAnswer[topic: LessonTopic, task: Integer] -> Text", "the answer to a task of a lesson, with the way to it", Exact, answer).cite(OWN)
        .ask(&["(answer|solution) (to|for|of) task {task} (of|in|from) [the lesson on] {topic}"])
        .examples(&[("answer to task 2 of adding fractions", "\"5/6\""), ("LessonAnswer[\"quadratic equations\", 3]", "\"x = \u{2212}3 or x = \u{2212}2\""), ("LessonAnswer[\"division\", 1]", "\"7 remainder 3\""), ("LessonAnswer[\"decimals\", 5]", "\"4.5 litres\"")]),
    Entry::run("LessonPaper[topic: LessonTopic, grade: SchoolGrade = Automatic] -> Any", "the tasks of a lesson to print, with room for the answers", Exact, paper).cite(OWN)
        .cards(&[("Answers", "LessonKey[topic, grade]")])
        .ask(&["(print|printable) (lesson|sheet|worksheet) (on|about|for) {topic} [for (grade|year|class) {grade}]", "printable {topic} (sheet|worksheet|lesson)", "(lesson|sheet|worksheet|work sheet) (on|about|for) {topic} (to print|on paper|for printing)"])
        .examples(&[("printable sheet on percentages", "LessonPaper[\"percentages\"]"), ("sheet about ratios to print", "LessonPaper[\"ratios\"]"), ("LessonPaper[\"fractions\", 7]", "LessonPaper[\"adding fractions\"]")]),
    Entry::run("LessonKey[topic: LessonTopic, grade: SchoolGrade = Automatic] -> Tabular", "all answers of a lesson in a table, each with its way", Exact, key).cite(OWN)
        .ask(&["(answers|solutions|key) (to|for|of) (lesson|sheet|worksheet) (on|about) {topic}"])
        .examples(&[("answers to the lesson on percentages", "LessonKey[\"percentages\"]"), ("Length[LessonKey[\"percentages\"]]", "5"), ("Total[Map[Length[LessonKey[#]] &, Map[First, Normal[Lessons[]]]]]", "101")]),
    Entry::run("TeacherNotes[topic: LessonTopic, grade: SchoolGrade = Automatic] -> Any", "for the teacher of a lesson: its goal, what it needs, what to talk about, and the common slips with the answers", Exact, notes).cite(OWN)
        .ask(&["[(teacher|teachers|teacher's|teaching)] notes (on|for|about) [the lesson on] {topic}", "lesson plan (on|for|about|in) {topic} [(for|in) (grade|year|class) {grade}]", "how (to|do i|can i|should i) teach {topic}", "(common|typical|usual|frequent) (mistakes|errors|slips) (with|in|on|when|about) {topic}"])
        .examples(&[("lesson plan on percentages", "TeacherNotes[\"percentages\"]"), ("how do I teach fractions", "TeacherNotes[\"equal fractions\"]"), ("common mistakes with negative numbers", "TeacherNotes[\"negative numbers\"]")]),
    Entry::run("LessonNotebook[topic: LessonTopic, grade: SchoolGrade = Automatic] -> Notebook", "a lesson as a notebook to give to a class: the answers are typed into its cells and stay in the file", Exact, notebook).cite(OWN)
        .ask(&["notebook (for|of|with) (the|a) lesson (on|about) {topic}", "lesson notebook (on|about|for) {topic}", "homework (on|about) {topic} as a notebook"])
        .examples(&[("notebook for a lesson on percentages", "LessonNotebook[\"percentages\"]"), ("homework on fractions as a notebook", "LessonNotebook[\"fractions\"]"), ("LessonNotebook[\"percentages\"][[1, 7, 1]]", "\"LessonTry[\\\"percentages\\\", 1, \\\"\\\"]\"")]),
    Entry::run("Lessons[] -> Tabular", "the lessons that are there, with their grades and goals", Exact, topics).cite(OWN)
        .ask(&["(which|what) (lessons|work sheets|topics for lessons) (are there|do you have|exist|can i do|can i take)", "(lessons|all lessons|list of lessons|math lessons|maths lessons|show me the lessons|show me a lesson|give me a lesson|lesson|a lesson|what can i learn|what can i learn here|what can you teach me|teach me math|teach me maths|teach me something|i want to learn math|i want to learn maths)"])
        .examples(&[("which lessons are there", "Lessons[]"), ("Length[Lessons[]]", "20"), ("teach me maths", "Lessons[]")]),
    Entry::run("LessonsForGrade[grade: SchoolGrade] -> Tabular", "the lessons for a grade, from 2 to 10", Exact, for_grade).cite(OWN)
        .ask(&["[(math|maths|mathematics)] (lessons|lesson|worksheets|worksheet|exercises|problems|questions|practice|topics|homework) for (grade|year|class) {grade}", "(grade|year|class) {grade} [(math|maths|mathematics)] (lessons|lesson|worksheets|worksheet|exercises|problems|questions|practice|topics|homework)", "what (do|should) (you|children|pupils|students|i) learn in [(math|maths) in] (grade|year|class) {grade}", "(math|maths) (for|in) (grade|year|class) {grade}", "(grade|year|class) {grade} (math|maths)"])
        .examples(&[("math worksheet for grade 7", "LessonsForGrade[7]"), ("grade 5 math", "LessonsForGrade[5]"), ("lessons for grade 9", "LessonsForGrade[9]"), ("LessonsForGrade[12]", "refused from grade 2 to grade 10")]),
    // ---------- tasks of one's own ----------
    Entry::run("TryFirst[question: Text, answer: Any, hints: List = {}] -> DynamicModule", "a task of your own with a field: it marks what is typed, gives your hints one by one, and the answer at the end", Exact, try_first).cite("the lessons, which work the same way")
        .examples(&[("ControlReplay[TryFirst[\"What is 7 times 8?\", 56], {}][[1, 1, 1]]", "\"What is 7 times 8?\""), ("TryFirst[\"What is 7 times 8?\", 56]", "DynamicModule[{typed = \"\", help = 0}, Column[{\"What is 7 times 8?\", Row[{InputField[Dynamic[typed], String], Button[\"Help\", help = help + 1]}, \"  \"], Dynamic[TryMark[56, typed, {}, help]]}]]"), ("TryFirst[\"What is 7 times 8?\", 56, {49}]", "refused text in quotes")]),
    Entry::means("TaskExample -> DynamicModule", "an example of a task of your own with a locked answer: put your question, answer and hints in place of these", "TryFirst[\"What is 7 times 8?\", 56, {\"7 times 7 is 49\"}]")
        .ask(&["(make|write|create) (a task|a question|an exercise|my own task|my own question) (with a locked answer|with hints|with a hidden answer)", "(locked|hidden) (answer|answers|solution|solutions)"])
        .examples(&[("write a task with hints", "TryFirst[\"What is 7 times 8?\", 56, {\"7 times 7 is 49\"}]")]),
    Entry::run("TryMark[answer: Any, typed: Text, hints: List = {}, help: Integer = 0] -> Any", "whether something typed is the answer to a task of your own, with the hints that were asked for", Exact, try_mark).cite("the lessons, which work the same way")
        .examples(&[("TryMark[56, \"56\"]", "\"Right.\""), ("TryMark[56, \"54\"]", "\"Not yet.\""), ("TryMark[1/2, \"0.5\"]", "\"Right.\""), ("TryMark[2 x + 6, \"2(x+3)\"]", "\"Right.\""), ("TryMark[\"Paris\", \" paris \"]", "\"Right.\""), ("TryMark[56, \"many\"]", "\"This cannot be read here, so it is not marked. Write a number or a formula\""), ("TryMark[56, \"\", {\"7 times 7 is 49\"}, 1]", "\"Hint 1: 7 times 7 is 49\"")]),
    // ---------- a class ----------
    Entry::run("LessonReport[folder: Text = \"\"] -> Tabular", "how far each notebook that a class handed in has got, from the files in a folder; it is worked out on your own machine only", Sourced, report).acts()
        .cards(&[("Common slips", "LessonSlips[folder]")])
        .ask(&["(report|results|overview) (on|of|for|about) (my class|the class|the lesson files|the files of my class|the homework)", "(how far is|how far did|who got how far in|how did) (my class|the class) [(get|do|come)]"])
        .examples(&[("LessonReport[]", "refused no file here with the work of a lesson"), ("how did my class do", "refused no file here with the work of a lesson"), ("(NotebookSave[Notebook[{Cell[\"LessonTry[\\\"percentages\\\", 1, \\\"15\\\"]\", \"Input\"]}], \"class/a.quod\"]; Normal[LessonReport[\"class\"]])", "{{\"a.quod\", \"percentages\", 1, 1, 5, \"2, 3, 4, 5\"}}")]).cite("the answers in the files, marked again"),
    Entry::run("LessonSlips[folder: Text = \"\"] -> Tabular", "the wrong answers in the notebooks that a class handed in, the most common one first", Sourced, slips).acts()
        .ask(&["(common|most common|typical) (slips|mistakes|errors) (of|in) (my class|the class|the homework)", "(which|what) (slip|mistake|error|slips|mistakes|errors) (is|are|was|were) most common in (my class|the class)"])
        .examples(&[("LessonSlips[]", "refused no file here with the work of a lesson"), ("which mistake is most common in my class", "refused no file here with the work of a lesson"), ("(NotebookSave[Notebook[{Cell[\"LessonTry[\\\"percentages\\\", 1, \\\"20\\\"]\", \"Input\"]}], \"class/a.quod\"]; Normal[LessonSlips[\"class\"]][[1, 1]])", "1")]).cite("the answers in the files, marked again"),
    Entry::run("LessonReportOf[work: List] -> Tabular", "the same report from answers that are written down here, and not in files", Exact, report_of).cite("the marks of the lessons")
        .examples(&[("Normal[LessonReportOf[{\"a.html\" -> {{\"percentages\", 1, \"15\"}, {\"percentages\", 2, \"12\"}}}]][[1]]", "{\"a.html\", \"percentages\", 1, 2, 5, \"2, 3, 4, 5\"}"), ("LessonReportOf[{1}]", "refused Write it as")]),
    Entry::run("LessonSlipsOf[work: List] -> Tabular", "the common slips from answers that are written down here, and not in files", Exact, slips_of).cite("the marks of the lessons")
        .examples(&[("Normal[LessonSlipsOf[{\"a.html\" -> {{\"percentages\", 1, \"20\"}}, \"b.html\" -> {{\"percentages\", 1, \"20 \"}, {\"percentages\", 2, \"4\"}}}]][[1, 1]]", "2"), ("Length[LessonSlipsOf[{\"a.html\" -> {{\"percentages\", 1, \"15\"}}}]]", "0")]),
    // ---------- not there yet ----------
    Entry::planned("LessonProfile[leave: List = {}] -> Any", "Leaving out functions for a class or an exam is not there yet. Until then nothing here can be locked, so it is no help against cheating")
        .ask(&["(exam mode|exam profile|test mode|lock functions|switch off functions|turn off solving) [for my class]"]),
    Entry::planned("LessonIn[language: LessonLanguage] -> Any", "The lessons are in English only. Another language needs people who teach in it")
        .ask(&["lessons in {language}"]),
    Entry::planned("OtherLesson[what: LessonWish] -> Any", "There is no lesson on this yet. Ask: which lessons are there. An explanation of a function stands on its page")
        .ask(&["(lesson|a lesson|tutorial|mini lesson|lesson plan) (on|about) {what}"]),
    Entry::kind("LessonLanguage", "a language that a lesson could be in", |e| e.as_str().is_some_and(|t| LANGUAGES.contains(&t))).read(|t| Some(t.trim().to_lowercase()).filter(|t| LANGUAGES.contains(&&**t)).map(Expr::str)).samples(&[("German", "\"german\""), ("Spanish", "\"spanish\"")]),
    Entry::kind("LessonWish", "something that somebody wants a lesson on", |e| e.as_str().is_some_and(|t| !t.trim().is_empty())).read(|t| Some(Expr::str(t.trim())).filter(|_| (2..60).contains(&t.trim().len()) && named(t).is_none() && !t.contains(['=', '[', '"', '{']))).samples(&[("calculus", "\"calculus\"")]),
]);
