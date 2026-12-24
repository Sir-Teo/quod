//! Texts: searching, cutting, padding, comparing, counting. Patterns are those of the kernel; there is no second matcher here.
//!
//! Typical questions: how many words are in "..." | is "level" a palindrome | edit distance between kitten and sitting
//! Truth: Python `str`, `re`, `textwrap`, `string.Template`; published readability examples
//! Traps: Letters of more than one code point; patterns of strings belong to the kernel's matcher, not to a second one;
//! text given by a person must not be read as a formula
//! Later: Full regular expressions, text search, grammar, interpretation of free text
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("strings", "Texts", &[
    // ---------- parts and pieces ----------
    Entry::known("StringPart[text: Text, n: Integer] -> Text", "the character at a place").ask(&["(character|letter) {n} of {text}"]).examples(&[("StringPart[\"hello\", 2]", "\"e\"")]),
    Entry::known("StringReplacePart[text: Text, new: Text, place: List] -> Text", "with the characters from one place to another replaced").examples(&[("StringReplacePart[\"hello\", \"XY\", {2, 3}]", "\"hXYlo\"")]),
    Entry::planned("StringExtract[text: Text, field: Any] -> Text", "a field of a text whose fields are parted by white space"),
    Entry::known("StringMatchQ[text: Text, pattern: Any] -> Truth", "does the whole text match a pattern?").examples(&[("StringMatchQ[\"hello\", \"he*\"]", "True")]),
    Entry::known("StringFreeQ[text: Text, pattern: Any] -> Truth", "does a pattern occur nowhere in a text?").examples(&[("StringFreeQ[\"hello\", \"ll\"]", "False")]),
    Entry::known("StringRepeat[text: Text, n: Integer] -> Text", "a text several times").ask(&["repeat {text} {n} times"]).examples(&[("StringRepeat[\"ab\", 3]", "\"ababab\"")]),
    Entry::known("StringInsert[text: Text, new: Text, place: Integer] -> Text", "with something put in at a place").ask(&["insert {new} into {text} at {place}"]).examples(&[("StringInsert[\"hello\", \"X\", 3]", "\"heXllo\"")]),
    Entry::known("StringDelete[text: Text, pattern: Any] -> Text", "without what matches a pattern").examples(&[("StringDelete[\"banana\", \"a\"]", "\"bnn\"")]),
    Entry::known("StringTrim[text: Text] -> Text", "without white space at both ends").ask(&["trim {text}"]).examples(&[("StringTrim[\"  hi there \"]", "\"hi there\"")]),
    Entry::known("StringPadLeft[text: Text, n: Integer, with: Text = \" \"] -> Text", "made longer at the front").ask(&["pad {text} on the left to {n} [with {with}]"]).examples(&[("StringPadLeft[\"7\", 3, \"0\"]", "\"007\"")]),
    Entry::known("StringPadRight[text: Text, n: Integer, with: Text = \" \"] -> Text", "made longer at the end").ask(&["pad {text} on the right to {n} [with {with}]"]).examples(&[("StringPadRight[\"7\", 3, \"0\"]", "\"700\"")]),
    Entry::known("StringPartition[text: Text, n: Integer] -> List", "in pieces of the same length").ask(&["split {text} into pieces of {n}"]).examples(&[("StringPartition[\"abcdef\", 2]", "{\"ab\", \"cd\", \"ef\"}")]),
    Entry::planned("InsertLinebreaks[text: Text, width: Integer = 78] -> Text", "with breaks, so that no line is longer").ask(&["wrap {text} at {width} characters"]),
    Entry::known("CharacterRange[from: Text, to: Text] -> List", "all characters between two").ask(&["(characters|letters) from {from} to {to}"]).examples(&[("CharacterRange[\"a\", \"e\"]", "{\"a\", \"b\", \"c\", \"d\", \"e\"}")]),
    Entry::known("Capitalize[text: Text] -> Text", "with a capital at the beginning").ask(&["capitalize {text}"]).examples(&[("Capitalize[\"hello world\"]", "\"Hello world\"")]),
    // ---------- templates ----------
    Entry::known("TemplateApply[template: Any, values: Any] -> Text", "a template with its gaps filled").examples(&[("TemplateApply[\"`1` and `2`\", {\"salt\", \"pepper\"}]", "\"salt and pepper\"")]),
    Entry::planned("FileTemplate[file: Text] -> Any", "a template from a file"),
    Entry::planned("TemplateSlot[name: Any] -> Any", "a gap in a template"),
    Entry::planned("TemplateExpression[e: Held] -> Any", "something in a template that is worked out when it is filled"),
    Entry::planned("StringFormat[format: Text, values: List] -> Text", "values written as a format such as \"%5.2f\" says"),
    Entry::planned("TextString[e: Any] -> Text", "any value as text that people can read"),
    // ---------- questions about a text ----------
    Entry::known("SyntaxQ[text: Text] -> Truth", "is it a well-formed expression?").examples(&[("SyntaxQ[\"1 + (2\"]", "False")]),
    Entry::known("UpperCaseQ[text: Text] -> Truth", "are all letters capitals?").examples(&[("UpperCaseQ[\"ABc\"]", "False")]),
    Entry::known("LowerCaseQ[text: Text] -> Truth", "are all letters small?").examples(&[("LowerCaseQ[\"abc\"]", "True")]),
    Entry::known("LetterQ[text: Text] -> Truth", "are there only letters?").examples(&[("LetterQ[\"ab1\"]", "False")]),
    Entry::known("DigitQ[text: Text] -> Truth", "are there only digits?").examples(&[("DigitQ[\"123\"]", "True")]),
    Entry::planned("PalindromeQ[text: Any] -> Truth", "does it read the same backwards?").ask(&["is {text} a palindrome"]),
    Entry::planned("Alphabet[language: Words = \"English\"] -> List", "the letters of a language").ask(&["letters of the {language} alphabet"]),
    Entry::planned("LetterNumber[letter: Words] -> Integer", "the place of a letter in the alphabet").ask(&["(place|position) of (the letter|) {letter} in the alphabet"]),
    Entry::planned("FromLetterNumber[n: Integer] -> Text", "the letter at a place of the alphabet").ask(&["(letter|character) number {n} of the alphabet"]),
    // ---------- counting ----------
    Entry::planned("CharacterCounts[text: Text] -> Any", "how often each character occurs").ask(&["how often does each character occur in {text}"]),
    Entry::planned("LetterCounts[text: Text] -> Any", "how often each letter occurs").ask(&["(letter frequencies|letter counts) (in|of) {text}", "how often does each letter occur in {text}"]),
    Entry::planned("WordCount[text: Text] -> Integer", "how many words there are").ask(&["how many words (are|) in {text}", "(word count|number of words) (of|in) {text}"]),
    Entry::planned("WordCounts[text: Text] -> Any", "how often each word occurs").ask(&["(word frequencies|word counts) (of|in) {text}", "how often does each word occur in {text}"]),
    Entry::planned("SentenceCount[text: Text] -> Integer", "how many sentences there are").ask(&["how many sentences (are|) in {text}"]),
    Entry::planned("SyllableCount[word: Words] -> Integer", "how many syllables a word has, by the rules of English spelling").ask(&["how many syllables (are|) in {word}", "how many syllables does {word} have"]),
    Entry::planned("ReadingTime[text: Text] -> Time", "how long it takes to read, at 238 words a minute").ask(&["how long does it take to read {text}"]),
    Entry::planned("FleschReadingEase[text: Text] -> Number", "how easy English text is to read; 60 to 70 is plain").ask(&["(reading ease|readability) of {text}"]),
    Entry::planned("FleschKincaidGrade[text: Text] -> Number", "the school year from which English text can be read").ask(&["(reading level|reading grade) of {text}"]),
    Entry::planned("TextWords[text: Text] -> List", "the words of a text").ask(&["words of {text}"]),
    Entry::planned("TextSentences[text: Text] -> List", "the sentences of a text").ask(&["sentences of {text}"]),
    Entry::planned("DeleteStopwords[text: Any] -> Any", "without the most common words, such as \"the\" and \"of\""),
    // ---------- how alike texts are ----------
    Entry::known("EditDistance[a: Text, b: Text] -> Integer", "the least number of changes that make one text the other").ask(&["(edit distance|Levenshtein distance) (between|of|from) {a} (and|to) {b}"]).examples(&[("EditDistance[\"kitten\", \"sitting\"]", "3")]),
    Entry::planned("DamerauLevenshteinDistance[a: Text, b: Text] -> Integer", "the same, where two swapped letters are one change").ask(&["Damerau Levenshtein distance (between|of) {a} and {b}"]),
    Entry::known("HammingDistance[a: Text, b: Text] -> Integer", "at how many places two texts of the same length differ").ask(&["Hamming distance (between|of) {a} and {b}"]).examples(&[("HammingDistance[\"karolin\", \"kathrin\"]", "3")]),
    Entry::planned("SequenceAlignment[a: Any, b: Any] -> List", "two sequences side by side, with their differences").ask(&["align {a} and {b}"]),
    Entry::planned("NeedlemanWunschSimilarity[a: Any, b: Any] -> Number", "how well two sequences fit from end to end"),
    Entry::planned("SmithWatermanSimilarity[a: Any, b: Any] -> Number", "how well the best parts of two sequences fit"),
    Entry::planned("SimilarityRules[name: Text] -> List", "how alike two letters count, such as BLOSUM62"),
    Entry::planned("LongestCommonSubsequence[a: Any, b: Any] -> Any", "the longest run that two texts share").ask(&["longest common (substring|part) of {a} and {b}"]),
    Entry::planned("LongestCommonSequence[a: Any, b: Any] -> Any", "the most that two texts share in the same order, with gaps").ask(&["longest common subsequence of {a} and {b}"]),
    Entry::planned("LongestOrderedSequence[list: List] -> List", "the longest part of a list that rises, with gaps").ask(&["longest increasing (subsequence|sequence) of {list}"]),
    Entry::planned("Diff[a: Any, b: Any] -> List", "what was put in and what was taken out").ask(&["differences between {a} and {b}"]),
    // ---------- letters of the world ----------
    Entry::planned("Transliterate[text: Text] -> Text", "in Latin letters").ask(&["transliterate {text}"]),
    Entry::planned("RemoveDiacritics[text: Text] -> Text", "without accents").ask(&["remove (the|) accents from {text}", "{text} without accents"]),
    Entry::planned("CharacterNormalize[text: Text, form: Text] -> Text", "in a normal form of Unicode, such as \"NFC\""),
    Entry::planned("StringToByteArray[text: Text, encoding: Text = \"UTF-8\"] -> Any", "the bytes of a text"),
    Entry::planned("ByteArrayToString[bytes: Any, encoding: Text = \"UTF-8\"] -> Text", "the text that some bytes stand for"),
    // ---------- words of a language; they need lists that are not in the program yet ----------
    Entry::planned("DictionaryWordQ[word: Words] -> Truth", "is it in the dictionary?").ask(&["is {word} a (word|real word)"]),
    Entry::planned("WordList[kind: Text = \"Common\"] -> List", "common words"),
    Entry::planned("RandomWord[n: Integer = 1] -> Any", "a word chosen at random").ask(&["random word"]),
    Entry::planned("Antonyms[word: Words] -> List", "words that mean the opposite").ask(&["(antonyms|opposite) of {word}"]),
    Entry::planned("WordStem[word: Words] -> Text", "the stem of an English word, by Porter's rules").ask(&["stem of {word}"]),
    Entry::planned("SpellingCorrectionList[word: Words] -> List", "words that could have been meant").ask(&["how do you spell {word}"]),
    Entry::planned("CommonName[thing: Any] -> Text", "the name that people use for a thing"),
    Entry::planned("Interpreter[kind: Text] -> Any", "reads text as a kind of value, such as a date or a number"),
    // ---------- parts of patterns, and options ----------
    Entry::planned("CharacterEncoding -> Text", "option: how characters are stored, such as UTF-8"),
    Entry::planned("$CharacterEncoding -> Text", "how characters are stored if nothing else is said"),
    Entry::planned("Whitespace -> Any", "in a pattern: white space"),
    Entry::planned("WhitespaceCharacter -> Any", "in a pattern: one character of white space"),
    Entry::planned("DigitCharacter -> Any", "in a pattern: a digit"),
    Entry::planned("LetterCharacter -> Any", "in a pattern: a letter"),
    Entry::planned("WordCharacter -> Any", "in a pattern: a letter or digit"),
    Entry::planned("PunctuationCharacter -> Any", "in a pattern: a punctuation mark"),
    Entry::planned("WordBoundary -> Any", "in a pattern: the edge of a word"),
    Entry::planned("StartOfString -> Any", "in a pattern: the beginning of the text"),
    Entry::planned("EndOfString -> Any", "in a pattern: the end of the text"),
    Entry::planned("StartOfLine -> Any", "in a pattern: the beginning of a line"),
    Entry::planned("EndOfLine -> Any", "in a pattern: the end of a line"),
    Entry::planned("NumberString -> Any", "in a pattern: a number"),
    Entry::planned("DatePattern[parts: List] -> Any", "in a pattern: a date"),
    Entry::planned("IgnoreCase -> Truth", "option: capitals and small letters count as the same"),
    Entry::planned("Overlaps -> Truth", "option: matches may overlap"),
]);
