# Texts

For everybody who works with words, names or lines of text. A text stands in quotes, and Quod can count, cut, search and change it.

## Count and take apart

```quod
StringLength["rhythm"]
```

```quod
WordCounts["the cat and the dog and the bird"]
```

- StringLength
- WordCount
- LetterCounts
- Characters
- StringSplit
- TextWords
- TextSentences

## Put together and cut

```quod
StringJoin["note", "book"]
```

- StringJoin
- StringTake
- StringDrop
- StringReverse
- StringRiffle
- StringPadLeft
- StringTrim

## Search and change

```quod
StringReplace["one fish, two fish", "fish" -> "cat"]
```

```quod
StringCases["4 apples and 12 pears", DigitCharacter ..]
```

- StringReplace
- StringCases
- StringContainsQ
- StringPosition
- StringCount
- StringMatchQ
- RegularExpression

## Play with words

```ask
is racecar a palindrome
```

```ask
caesar cipher of hello with shift 3
```

- PalindromeQ
- AnagramQ
- CaesarShift
- MorseCode
- Rot13
- ScrabbleScore
- SyllableCount
- EditDistance

What a word means, how it is spelled, what rhymes with it and which word fits a gap is in [Words and spelling](guide:words).

## Not there yet

- Turning letters of one alphabet into another.
- Correcting a whole text. One word at a time works.
