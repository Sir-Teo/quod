//! Words: what they mean, others that mean the same or the opposite, how they are spelled, said and bent, and words that fit
//! a gap, a rhyme or a handful of letters. English only.
//!
//! Typical questions: define ubiquitous | synonyms of happy | opposite of generous | what does NASA stand for | plural of
//! mouse | past tense of go | how do you spell recieve | anagrams of listen | 5 letter words starting with qu | c_t__h |
//! what rhymes with cat | how many syllables in chocolate | how do you pronounce colonel
//! Truth: Open English WordNet 2026, the English Speller Database (SCOWL) and the CMU Pronouncing Dictionary, as they stand;
//! school grammars for the examples
//! Traps: a word that is not in a list may still be one; sounds are those of North America; words that can offend are marked
//! in the tables, are explained if somebody asks for them, and never stand in a list; most words have several meanings
//! Later: word origins, other languages, anagrams of several words, word ladders
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Sourced}, Entry};
mod data;
mod dict;
mod find;
mod form;
mod part;
mod sound;

const WORDNET: &str = "Open English WordNet 2026, CC BY 4.0, derived from Princeton WordNet";
const SCOWL: &str = "English Speller Database (SCOWL), up to size 80";
const CMU: &str = "CMU Pronouncing Dictionary";
macro_rules! the { () => { "(the word|the term|the expression|)" } }

pub const AREA: Area = Area::new("words", "Words", &[
    // ---------- what people type ----------
    Entry::kind("EnglishWord", "a word, or a few that belong together: happy, ice cream, NASA", dict::is_word).read(dict::read_word).said(dict::said_word).samples(&[("happy", "\"happy\""), ("ice cream", "\"ice cream\""), ("NASA", "\"NASA\"")]),
    Entry::kind("WordsShown", "how many are shown: a whole number above 0, or All", dict::is_most).samples(&[("3", "3"), ("all", "All")]),
    Entry::kind("Tongue", "a language other than English: Spanish, Japanese", dict::is_tongue).read(dict::read_tongue).samples(&[("spanish", "\"Spanish\"")]),
    Entry::kind("SpokenText", "a word or a sentence in letters", sound::is_spoken).read(sound::read_spoken).said(dict::said_word).samples(&[("strawberry", "\"strawberry\""), ("\"New York\"", "\"New York\"")]),
    Entry::kind("LetterTiles", "letters in any order, with ? for any one: tca, q z a e", find::is_letters).read(find::read_letters).said(dict::said_word).samples(&[("tca", "\"tca\""), ("a t c r s", "\"atcrs\"")]),
    Entry::kind("WordSearch", "conditions for words: 5 letter words starting with qu, c_t__h", find::is_search).read(find::read_search).said(find::said_search).samples(&[("5 letter words starting with qu", "{\"length\" -> 5, \"starts\" -> \"qu\"}"), ("c_t__h", "{\"pattern\" -> \"c_t__h\"}"), ("5 letter word s _ a _ e", "{\"length\" -> 5, \"pattern\" -> \"s_a_e\"}"), ("words with q and no u", "{\"letters\" -> \"q\", \"without\" -> \"u\"}")]),
    Entry::kind("WordQuestion", "a question that is a search as a whole: words ending in tion", find::is_question).read(find::question).samples(&[("5 letter words starting with qu", "FindWords[{\"length\" -> 5, \"starts\" -> \"qu\"}]")]).cards(&[("The same in alphabetical order", "AlphabeticalRow[#]")]),

    // ---------- meanings ----------
    Entry::run("WordDefinition[word: EnglishWord, most: WordsShown = 6] -> Layout", "what a word means, the most usual meanings first", Sourced, dict::define).cite(WORDNET)
        .ask(&[concat!("define ", the!(), " {word}"), concat!("(definition|meaning|dictionary meaning) of ", the!(), " {word}"), concat!("what does ", the!(), " {word} mean"), "{word} (definition|meaning)", concat!("meant by ", the!(), " {word}"), "dictionary {word}"])
        .cards(&[("Synonyms", "SynonymsByMeaning[word]"), ("Opposites", "Antonyms[word]"), ("How it is said", "Pronunciation[word]")])
        .examples(&[
            ("define ubiquitous", "Grid[{{\"1\", \"adjective\", \"being present everywhere at once\"}}]"), ("Length[Part[WordDefinition[\"run\"], 1]]", "6"), ("Length[Part[WordDefinition[\"mice\", 1], 1]]", "1"),
            ("what does lol mean", "Grid[{{\"abbreviation\", \"laughing out loud\"}}]"), ("define the", "refused leaves out small words"), ("define flumpish", "refused not in the dictionary"),
        ]),
    Entry::run("Synonyms[word: EnglishWord] -> Layout", "words that mean the same, or nearly", Sourced, dict::synonyms).cite(WORDNET)
        .ask(&[concat!("(synonym|synonyms|another word|other words|other word|similar words|a different word) (of|for|to) ", the!(), " {word}"), "{word} (synonym|synonyms|thesaurus)", "words (that mean|meaning) {word}", "words that mean the same as {word}", "words (similar to|like) {word}", "thesaurus {word}"])
        .cards(&[("By meaning", "SynonymsByMeaning[word]")])
        .examples(&[("synonyms of car", "Row[{\"machine\", \"automobile\", \"auto\", \"motorcar\", \"railway car\", \"railroad car\", \"railcar\", \"gondola\", \"elevator car\", \"cable car\"}, \", \"]"), ("synonym of serendipity", "refused no other word")]),
    Entry::run("SynonymsByMeaning[word: EnglishWord] -> Layout", "synonyms next to the meaning that they belong to", Sourced, dict::by_meaning).cite(WORDNET)
        .examples(&[("Part[SynonymsByMeaning[\"car\"], 1, 1]", "{\"noun, a motor vehicle with four wheels; usually propelled by an internal combustion engine\", \"machine, automobile, auto, motorcar\"}"), ("SynonymsByMeaning[\"serendipity\"]", "refused no other word")]),
    Entry::run("Antonyms[word: EnglishWord] -> Layout", "words that mean the opposite", Sourced, dict::opposites).cite(WORDNET)
        .ask(&[concat!("(antonym|antonyms|opposite|opposites|contrary) (of|for|to) ", the!(), " {word}"), "{word} (antonym|antonyms|opposite)", "words that mean the opposite of {word}"])
        .examples(&[("Part[Antonyms[\"hot\"], 1, 1]", "\"cold\""), ("Antonyms[\"increase\"]", "Row[{\"decrease\", \"decrement\"}, \", \"]"), ("Part[Antonyms[\"generous\"], 1, 1]", "\"stingy\""), ("opposite of table", "refused no opposite")]),
    Entry::run("NarrowerTerms[word: EnglishWord] -> Layout", "kinds of a thing", Sourced, dict::narrower).cite(WORDNET)
        .ask(&["(types|kinds|sorts|different types|different kinds|examples) of {word}", "{word} (types|kinds)"])
        .examples(&[("types of primary color", "Row[{\"primary color for light\", \"primary color for pigments\", \"primary subtractive color for light\"}, \", \"]"), ("Take[Part[NarrowerTerms[\"triangle\"], 1], -2]", "{\"scalene triangle\", \"Pythagorean triangle\"}"), ("NarrowerTerms[\"serendipity\"]", "refused no kinds")]),
    Entry::run("BroaderTerms[word: EnglishWord] -> Layout", "what a thing is a kind of, step by step", Sourced, dict::broader).cite(WORDNET)
        .ask(&["(broader|wider|more general) (term|terms|word|words) (of|for|than) {word}", "{word} is a (kind|type|sort) of what", "(kind|type|sort) of thing is (a|an) {word}"])
        .examples(&[("Take[Part[BroaderTerms[\"oak tree\"], 1], 3]", "{\"tree\", \"woody plant\", \"vascular plant\"}"), ("BroaderTerms[\"physical entity\"]", "Row[{\"entity\"}, \", \"]"), ("BroaderTerms[\"quickly\"]", "refused no wider word")]),
    Entry::run("WordUnder[word: EnglishWord, wider: EnglishWord] -> Text", "is a thing a kind of another, by the dictionary: in which meaning it is", Sourced, dict::is_kind).cite(WORDNET)
        .ask(&[concat!("does the dictionary put ", the!(), " {word} under {wider}")])
        .examples(&[("WordUnder[\"oak tree\", \"plant\"]", "\"yes, in the meaning: a deciduous tree of the genus Quercus; has acorns and lobed leaves\""), ("WordUnder[\"tomato\", \"fish\"]", "refused does not say"), ("WordUnder[\"water\", \"element\"]", "refused does not say"), ("WordUnder[\"trumpet\", \"instrument\"]", "\"yes, in the meaning: a brass musical instrument with a brilliant tone; has a narrow tube and a flared bell and is played by means of valves\""), ("WordUnder[\"cow\", \"person\"]", "refused does not say"), ("WordUnder[\"coffee\", \"fruit\"]", "refused does not say")]),
    Entry::run("AbbreviationMeaning[short: EnglishWord] -> Layout", "what an abbreviation stands for", Sourced, dict::stands_for).cite("Open English WordNet 2026; the abbreviations of messages were written down by hand")
        .ask(&["what does (the word|the abbreviation|the acronym|) {short} stand for", "what (do|does) the letters {short} stand for", "{short} stands for", "(the abbreviation|the acronym|) {short} (short for|an abbreviation of|an abbreviation for|an acronym for)", "(full form|long form|abbreviation) (of|for) {short}", "{short} (abbreviation|acronym|full form)"])
        .examples(&[("Part[AbbreviationMeaning[\"NASA\"], 1, 1, 1]", "\"National Aeronautics and Space Administration\""), ("Part[AbbreviationMeaning[\"DNA\"], 1, 1, 1]", "\"deoxyribonucleic acid\""), ("what does brb stand for", "Grid[{{\"be right back\", \"in messages and mails\"}}]"), ("AbbreviationMeaning[\"zqxj\"]", "refused does not know what")]),
    Entry::run("DictionaryWordQ[word: EnglishWord] -> Truth", "does a dictionary have this word?", Sourced, dict::is_known).cite("Open English WordNet 2026; English Speller Database (SCOWL)")
        .ask(&[concat!("is ", the!(), " {word} (a word|a real word|a valid word|an english word|a proper word|a scrabble word|in the dictionary)"), concat!("does ", the!(), " {word} exist")])
        .examples(&[("is irregardless a word", "True"), ("is flumpish a real word", "False"), ("DictionaryWordQ[\"qi\"]", "True")]),
    Entry::run("SpellingCorrectionList[word: EnglishWord] -> Layout", "how a word is spelled: the word itself if it is right, or else what may have been meant", Sourced, dict::spelling).cite(SCOWL)
        .ask(&[concat!("how (do you|do i|to|does one) spell ", the!(), " {word}"), concat!("(correct spelling|right spelling|spelling|proper spelling) of ", the!(), " {word}"), "(spell|spell check|spellcheck) {word}", "is {word} (spelled|spelt) (right|correctly|correct|ok)", "{word} (spelling|spelled correctly)", "how is {word} (spelled|spelt|written)"])
        .examples(&[("Part[SpellingCorrectionList[\"recieve\"], 1, 1]", "\"receive\""), ("Part[SpellingCorrectionList[\"definately\"], 1, 1]", "\"definitely\""), ("Part[SpellingCorrectionList[\"accomodate\"], 1, 1]", "\"accommodate\""), ("Part[SpellingCorrectionList[\"seperate\"], 1, 1]", "\"separate\""), ("Part[SpellingCorrectionList[\"tommorow\"], 1, 1]", "\"tomorrow\""), ("how do you spell necessary", "Row[{\"necessary\"}, \", \"]"), ("spell xqzvwkj", "refused not in the dictionary")]),
    Entry::run("WordChoice[word: EnglishWord, other: EnglishWord] -> Layout", "two words that are easily mixed up: affect or effect, center or centre", Sourced, dict::choose).cite(WORDNET)
        .ask(&["(difference|differences|the difference) between (the words|the word) {word} and {other}", "is it (spelled|spelt|written|) {word} or {other}", "(spelling|which spelling is right|which is correct|which is right|which word is right) {word} or {other}", "(when to use|should i use|do i write|do i use|when do i use) {word} (or|and) {other}"])
        .examples(&[
            ("is it recieve or receive", "Grid[{{\"receive\", \"verb: get something; come into possession of\"}}]"), ("is receive or recieve correct", "Grid[{{\"receive\", \"verb: get something; come into possession of\"}}]"), ("is it center or centre", "WordChoice[\"center\", \"centre\"]"),
            ("Part[WordChoice[\"affect\", \"effect\"], 1, 2]", "{\"effect\", \"noun: a phenomenon that follows and is caused by some previous phenomenon\"}"), ("WordChoice[\"flumpish\", \"zorple\"]", "refused Neither of the two"), ("WordChoice[\"cat\", \"cat\"]", "refused same word twice"),
        ]),
    Entry::run("SpellingVariants[word: EnglishWord] -> Any", "the American and the British spelling of a word", Sourced, form::spellings).cite(SCOWL)
        .ask(&[concat!("(british|american|uk|us|english) (spelling|spellings|version) (of|for) ", the!(), " {word}"), "how do (americans|the british|british people|the english|you) spell {word} in (american|british) english", "how do (americans|the british|british people|brits) spell {word}", "{word} in (british|american) (english|spelling)", "{word} (british or american|american or british|british spelling|american spelling|british vs american)"])
        .examples(&[("british spelling of color", "{\"American\" -> \"color\", \"British\" -> \"colour\"}"), ("american spelling of centre", "{\"American\" -> \"center\", \"British\" -> \"centre\"}"), ("SpellingVariants[\"table\"]", "refused one spelling")]),

    // ---------- forms ----------
    Entry::run("Pluralize[noun: EnglishWord] -> Text", "the plural of a noun", Sourced, form::plural).worked_out().revision(2).cite(SCOWL)
        .ask(&[concat!("(plural|plurals|plural form) (of|for|) ", the!(), " {noun}"), "{noun} (plural|in the plural|plural form)", "more than one {noun}"])
        .examples(&[("plural of mouse", "\"mice\""), ("plural of child", "\"children\""), ("plural of box", "\"boxes\""), ("plural of information", "refused hardly ever"), ("plural of city", "\"cities\""), ("plural of sheep", "\"sheep\""), ("plural of person", "\"people\""), ("plural of staff", "\"staffs\""), ("plural of genius", "\"geniuses\""), ("Pluralize[\"attorney general\"]", "\"attorneys general\""), ("Pluralize[\"major general\"]", "\"major generals\""), ("plural of octopus", "\"octopuses\""), ("Pluralize[\"mother-in-law\"]", "\"mothers-in-law\""), ("Pluralize[\"mice\"]", "refused plural of mouse already")]),
    Entry::run("Singularize[noun: EnglishWord] -> Text", "the singular of a plural", Sourced, form::singular).worked_out().cite(SCOWL)
        .ask(&[concat!("(singular|singular form) (of|for) ", the!(), " {noun}"), "{noun} (singular|in the singular)"])
        .examples(&[("singular of geese", "\"goose\""), ("singular of criteria", "\"criterion\""), ("Singularize[\"boxes\"]", "\"box\""), ("Singularize[\"happy\"]", "refused not the plural")]),
    Entry::run("PastTense[verb: EnglishWord] -> Text", "the past tense of a verb", Sourced, form::past).worked_out().revision(2).cite(SCOWL)
        .ask(&[concat!("(past tense|simple past|past form|past) of ", the!(), " {verb}"), "{verb} (past tense|in the past tense|simple past)"])
        .cards(&[("All forms", "VerbForms[verb]")])
        .examples(&[("past tense of go", "\"went\""), ("past tense of swim", "\"swam\""), ("past tense of stop", "\"stopped\""), ("past tense of play", "\"played\""), ("past tense of lead", "\"led\""), ("past tense of cost", "\"cost\""), ("past tense of relay", "\"relayed\""), ("PastTense[\"went\"]", "refused the past tense of go"), ("PastTense[\"table\"]", "\"tabled\"")]),
    Entry::run("VerbForms[verb: EnglishWord] -> Any", "all forms of a verb", Sourced, form::verbs).worked_out().revision(2).cite(SCOWL)
        .ask(&[concat!("(conjugate|conjugation of|verb forms of|forms of the verb|principal parts of) ", the!(), " {verb}"), concat!("(past participle|present participle|participle|ing form|gerund|third person) (of|for) ", the!(), " {verb}"), "{verb} (past participle|verb forms|conjugation)"])
        .examples(&[("past participle of write", "{\"base form\" -> \"write\", \"he, she, it\" -> \"writes\", \"past tense\" -> \"wrote\", \"past participle\" -> \"written\", \"-ing form\" -> \"writing\"}"), ("VerbForms[\"be\"]", "{\"base form\" -> \"be\", \"he, she, it\" -> \"is\", \"past tense\" -> \"was\", \"past participle\" -> \"been\", \"-ing form\" -> \"being\"}"), ("VerbForms[\"beauty\"]", "refused as a verb")]),
    Entry::run("ComparativeForms[adjective: EnglishWord] -> Any", "the comparative and the superlative of an adjective or an adverb", Sourced, form::compare).worked_out().revision(2).cite(SCOWL)
        .ask(&[concat!("(comparative|superlative|comparative form|superlative form|comparative and superlative|comparison) (of|for) ", the!(), " {adjective}"), "{adjective} (comparative|superlative|comparative and superlative)"])
        .examples(&[("comparative of good", "{\"comparative\" -> \"better\", \"superlative\" -> \"best\"}"), ("superlative of happy", "{\"comparative\" -> \"happier\", \"superlative\" -> \"happiest\"}"), ("comparative of fun", "{\"comparative\" -> \"more fun\", \"superlative\" -> \"most fun\"}"), ("comparative of big", "{\"comparative\" -> \"bigger\", \"superlative\" -> \"biggest\"}"), ("ComparativeForms[\"beautiful\"]", "{\"comparative\" -> \"more beautiful\", \"superlative\" -> \"most beautiful\"}"), ("ComparativeForms[\"table\"]", "refused neither as an adjective")]),

    // ---------- sounds ----------
    Entry::run("Rhymes[word: EnglishWord] -> Any", "words that rhyme with this one, the common ones first", Sourced, sound::rhymes).cite(CMU)
        .ask(&[concat!("(rhyme|rhymes|words that rhyme|words rhyming|rhyming words|what rhymes|what are the rhymes|what are the rhymes of|rhymes of|rhyme of|the rhymes of|what word rhymes|what words rhyme|a word that rhymes|word that rhymes|rhymes for) (with|for|to|) ", the!(), " {word}"), "{word} (rhymes|rhyme|rhyming words)"])
        .examples(&[("Part[Rhymes[\"cat\"], 1, 1]", "\"at\""), ("what rhymes with orange", "\"no word in the pronouncing dictionary rhymes with orange\""), ("Part[Rhymes[\"nation\"], 1, 1]", "\"station\""), ("rhymes with ocean", "Row[{\"motion\", \"notion\", \"potion\", \"lotion\", \"commotion\", \"devotion\", \"emotion\", \"promotion\", \"demotion\", \"locomotion\"}, \", \"]"), ("Rhymes[\"flumpish\"]", "refused not in the dictionary")]),
    Entry::run("RhymeQ[word: EnglishWord, other: EnglishWord] -> Truth", "do two words rhyme?", Sourced, sound::rhyme).cite(CMU)
        .ask(&["(does|do) {word} rhyme with {other}", "(do|does) {word} and {other} rhyme"])
        .examples(&[("does ruff rhyme with tough", "True"), ("RhymeQ[\"cough\", \"though\"]", "False"), ("do moon and spoon rhyme", "True"), ("RhymeQ[\"cat\", \"flumpish\"]", "refused not in the dictionary")]),
    Entry::run("Homophones[word: EnglishWord] -> Any", "words that are said alike and written in another way", Sourced, sound::homophones).cite(CMU)
        .ask(&[concat!("(homophone|homophones|words that sound like|words that sound the same as|words pronounced like|word that sounds like|what sounds like|sounds like) (of|for|) ", the!(), " {word}"), "{word} (homophone|homophones)"])
        .examples(&[("homophones of flour", "Row[{\"flower\"}, \", \"]"), ("Homophones[\"knight\"]", "Row[{\"night\", \"nite\"}, \", \"]"), ("Homophones[\"orange\"]", "\"no other word in the pronouncing dictionary sounds like orange\"")]),
    Entry::run("Pronunciation[word: EnglishWord] -> Text", "how a word is said, in the International Phonetic Alphabet", Sourced, sound::pronunciation).cite(CMU)
        .ask(&[concat!("how (do you|do i|to|is) (pronounce|say the word) ", the!(), " {word}"), concat!("(pronunciation|phonetic spelling|ipa|phonetic transcription) (of|for) ", the!(), " {word}"), "{word} (pronunciation|ipa|pronounced)", "how is {word} pronounced"])
        .examples(&[("Pronunciation[\"happy\"]", "\"/\u{2c8}h\u{e6}pi/\""), ("Pronunciation[\"colonel\"]", "\"/\u{2c8}k\u{25d}n\u{259}l/\""), ("Pronunciation[\"flumpish\"]", "refused not in the dictionary")]),
    Entry::run("ArticleBefore[word: EnglishWord] -> Text", "does a or an stand before a word?", Sourced, sound::article).worked_out().cite(CMU)
        .ask(&["(a or an|article|article a or an|is it a or an|a or an article|do you say a or an) [(before|with|in front of|for)] {word}"])
        .examples(&[("a or an hour", "\"an hour\""), ("article a or an before university", "\"a university\""), ("is it a or an apple", "\"an apple\""), ("ArticleBefore[\"honest\"]", "\"an honest\""), ("ArticleBefore[\"flumpish\"]", "refused not in the dictionary")]),
    Entry::run("WordSyllables[text: SpokenText] -> Integer", "how many syllables a word or a sentence has as it is said", Sourced, sound::count).worked_out().cite(CMU)
        .ask(&["how many syllables are in {text}", "how many syllables [(are|are there)] in [(the word|the name|the phrase|the sentence|the text|the following text)] {text}", "how many syllables (does|has) [(the word|the name|the phrase|the sentence|the text)] {text} [have]", "(syllables|number of syllables|syllable count) (of|in|for) [(the word|the name|the phrase|the sentence|the text)] {text}"])
        .examples(&[("how many syllables in banana", "3"), ("syllables in people", "2"), ("WordSyllables[\"strengths\"]", "1"), ("how many syllables in an old silent pond", "5"), ("syllables in \"A frog jumps into the pond.\"", "7"), ("WordSyllables[\"17\"]", "refused sentence in letters")]),

    // ---------- letters ----------
    Entry::run("FindWords[search: WordSearch, most: WordsShown = 60] -> Layout", "words with a length, a beginning, an ending, letters or gaps, the common ones first", Sourced, find::find).cite(SCOWL)
        .ask(&["(find|crossword|crossword clue|crossword solver) {search}"])
        .examples(&[
            ("5 letter words starting with qu", "FindWords[{\"length\" -> 5, \"starts\" -> \"qu\"}]"), ("cl_t_h", "Row[{\"clutch\"}, \", \"]"), ("Part[FindWords[{\"letters\" -> \"q\", \"without\" -> \"u\", \"length\" -> 2}], 1]", "{\"qi\"}"),
            ("FindWords[{\"length\" -> 9, \"starts\" -> \"xzq\"}]", "refused none of them fits"), ("4 letter words with two o's and k and b", "Row[{\"book\", \"kobo\"}, \", \"]"), ("4 letter words not ending in s", "FindWords[{\"length\" -> 4, \"not ends\" -> \"s\"}]"), ("5 letter words that do not contain e", "FindWords[{\"length\" -> 5, \"without\" -> \"e\"}]"), ("words starting with a or b", "FindWords[{\"starts\" -> \"a|b\"}]"),
            ("words with at least 20 letters starting with un", "FindWords[{\"least\" -> 20, \"starts\" -> \"un\"}]"), ("5 letter words with y in the middle", "FindWords[{\"length\" -> 5, \"pattern\" -> \"__y__\"}]"),
            ("FindWords[{\"length\" -> 3, \"starts\" -> \"zo|zi\", \"not ends\" -> \"t\"}]", "Row[{\"zip\", \"zoo\", \"zig\", \"zoa\", \"zin\", \"zos\"}, \", \"]"), ("words ending in endous", "Row[{\"horrendous\", \"tremendous\", \"stupendous\"}, \", \"]"),
        ]),
    Entry::run("AlphabeticalRow[words: WordQuestion] -> Layout", "the words of an answer in the order of the alphabet", Exact, find::sorted).cite("the order of the alphabet")
        .examples(&[("AlphabeticalRow[Rhymes[\"ocean\"]]", "Row[{\"commotion\", \"demotion\", \"devotion\", \"emotion\", \"locomotion\", \"lotion\", \"motion\", \"notion\", \"potion\", \"promotion\"}, \", \"]"), ("AlphabeticalRow[Homophones[\"flour\"]]", "refused six words or more")]),
    Entry::run("CountWords[search: WordSearch] -> Integer", "how many words of the list fit", Sourced, find::count).cite(SCOWL)
        .ask(&["how many {search} [(are there|exist)]"])
        .examples(&[("CountWords[{\"length\" -> 2, \"starts\" -> \"q\"}]", "1"), ("how many 5 letter words start with qu", "CountWords[{\"length\" -> 5, \"starts\" -> \"qu\"}]")]),
    Entry::run("Anagrams[letters: LetterTiles] -> Layout", "words with exactly these letters", Sourced, find::anagrams).cite(SCOWL)
        .ask(&[concat!("(anagram|anagrams|anagram solver) (of|for|from|) ", the!(), " {letters}"), "{letters} (anagram|anagrams)"])
        .examples(&[("anagram of listen", "Row[{\"silent\", \"enlist\", \"inlets\", \"tinsel\"}, \", \"]"), ("anagrams of tea", "Row[{\"eat\", \"ate\", \"eta\"}, \", \"]"), ("Anagrams[\"qzx\"]", "refused no single word")]),
    Entry::run("UnscrambleLetters[letters: LetterTiles] -> Layout", "the words that mixed letters make", Sourced, find::unscramble).cite(SCOWL)
        .ask(&["(unscramble|jumbled|scrambled) (the letters|the word|letters|word|these letters|letters|this word|) {letters}", "(what word is|which word is|descramble|unjumble|unmix) {letters}", "{letters} (unscramble|unscrambled)", "(rearrange|sort out) the letters {letters}"])
        .examples(&[("unscramble tca", "Row[{\"act\", \"cat\"}, \", \"]"), ("unscramble pleap", "Row[{\"apple\"}, \", \"]")]),
    Entry::run("WordsFromLetters[letters: LetterTiles] -> Layout", "words that can be made of some of these letters, the longest first", Sourced, find::from_letters).cite(SCOWL)
        .ask(&["(words|make words|scrabble words|all words|make a word|find words) (from|out of|using) (the letters|letters|these letters|) {letters}", "(what words can i make|what words can be made|which words can i make|words i can make|words you can make|what can i spell) (with|from|out of|using) (the letters|letters|these letters|) {letters}", "(scrabble words|scrabble help|words in scrabble|scrabble solver) (with|for|) (the letters|letters|) {letters}"])
        .examples(&[("words from the letters a c t", "Grid[{{\"3 letters\", \"act, cat\"}, {\"2 letters\", \"at, ta\"}}]"), ("WordsFromLetters[\"qzx\"]", "refused No word of the list")]),
    Entry::run("RandomWord[length: Integer = 0] -> Text", "a common word by chance; 0 stands for any length", Sourced, find::random).cite(SCOWL)
        .ask(&["(random word|random english word|a random word|pick a word|random word generator)", "(random|pick a random) {length} letter word"])
        .examples(&[("StringLength[RandomWord[7]]", "7"), ("DictionaryWordQ[RandomWord[]]", "True"), ("RandomWord[39]", "refused no common word")]),

    // ---------- small things ----------
    Entry::kind("WordPart", "a beginning or an ending of words with its hyphen: bio-, -itis", part::is_part).read(part::read).said(dict::said_word).samples(&[("bio-", "\"bio-\""), ("-itis", "\"-itis\"")]),
    Entry::run("WordPartMeaning[part: WordPart] -> Text", "what a prefix or a suffix means", Sourced, part::meaning).cite("the usual meanings as school books of English give them, written down for Quod")
        .ask(&["(meaning of|what does|what is) [the] [(prefix|suffix|ending|beginning)] {part} [(mean|meaning|in words)]", "(prefix|suffix|ending) {part} [(mean|meaning|means)]"])
        .examples(&[("what does -itis mean", "\"inflammation\""), ("prefix bio- meaning", "\"life\""), ("WordPartMeaning[\"-xyz\"]", "refused is not among them")]),
    Entry::run("PigLatin[text: SpokenText] -> Text", "a word or a sentence in pig latin", Exact, part::pig_latin).cite("the rules of the game: the consonants before the first vowel go to the end, and ay follows")
        .ask(&["pig latin (for|of) {text}", "{text} in pig latin", "(translate|say|write) {text} (to|into|in) pig latin"])
        .examples(&[("pig latin for string", "\"ingstray\""), ("PigLatin[\"quick apple\"]", "\"ickquay appleway\""), ("PigLatin[\"rhythm\"]", "\"ythmrhay\"")]),
    Entry::run("PagesOfWords[words: Number] -> Any", "about how many pages a number of words fills", Exact, part::pages).cite("the usual 250 words for a page with double spacing")
        .ask(&["how many pages (is|are|do|does|for) {words} words [(fill|make|take)]", "{words} words (in pages|is how many pages|to pages|how many pages)"])
        .examples(&[("how many pages is 1500 words", "{\"pages with single spacing, about\" -> 3., \"pages with double spacing, about\" -> 6.}"), ("PagesOfWords[0]", "refused 1 or more")]),
    Entry::run("WordsPerMinute[words: Number, minutes: Number] -> Number", "how fast somebody types, reads or speaks", Exact, part::speed).cite("a division")
        .ask(&["[(how many)] words per minute [(is|are|for|if)] {words} words in {minutes} minutes", "{words} words in {minutes} minutes [(is how many|how many|in)] (words per minute|wpm)", "wpm {words} words [in] {minutes} minutes"])
        .examples(&[("how many words per minute 300 words in 5 minutes", "60"), ("WordsPerMinute[100, 0]", "refused longer than 0")]),

    // ---------- waits for data ----------
    Entry::planned("WordOrigin[word: EnglishWord] -> Text", "where a word comes from. There is no dictionary of origins with a licence that Quod can use")
        .ask(&[concat!("(origin|origins|etymology|history) of the word {word}"), "etymology of {word}", "where does the word {word} come from", "{word} etymology"]),
    Entry::planned("WordTranslation[word: EnglishWord, tongue: Tongue] -> Text", "a word in another language. Quod has English words only")
        .ask(&["how do you say {word} in {tongue}", "translate {word} (to|into|in) {tongue}", "{tongue} (word|translation) (for|of) {word}"]),
]);
