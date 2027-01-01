//! Text. Positions count characters, not bytes, so accents and other alphabets are what a person expects.
use super::part::run;
use super::regex::{self, At, Machine, Named, Re, Regex, Set};
use super::seq::*;
use super::R;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr, Sym};
use quod_num::work;

pub(super) const FUNCTIONS: &[Function] = &[
    f("StringJoin", "\"a\" <> \"b\" puts texts one after the other").run(Exact, join).examples(&[("\"ab\"<>\"c\"", "\"abc\""), ("StringJoin[{\"a\",{\"b\"}}]", "\"ab\"")]),
    f("StringLength", "the number of characters").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| on_text(cx, &a[0], "StringLength", |_, s| Ok(Expr::from(count(s) as i64)))).examples(&[("StringLength[\"abc\"]", "3")]),
    f("StringTake", "StringTake[s, n] is the first n characters; {m, n} those from m to n").args(2, 2).run(Exact, |cx, a| pieces(cx, a, "StringTake", true)).examples(&[("StringTake[\"abcd\",2]", "\"ab\""), ("StringTake[\"abcd\",{2,3}]", "\"bc\"")]),
    f("StringDrop", "StringDrop[s, n] is s without its first n characters").args(2, 2).run(Exact, |cx, a| pieces(cx, a, "StringDrop", false)).examples(&[("StringDrop[\"abcd\",-1]", "\"abc\"")]),
    f("StringPart", "StringPart[s, n] is character n").args(2, 2).run(Exact, |cx, a| {
        let n = a[1].clone();
        each(cx, a, "StringPart", &|cx, s| {
            let t = Text::new(cx, s)?;
            let one = |cx: &Cx, n: &Expr| match n.as_i64() {
                Some(k) => super::part::index(k, t.len()).map_or_else(|| cx.refuse(Kind::Input, format!("There is no character {k}: there are {}", t.len())), |k| Ok(Some(Expr::str(t.slice(k, k + 1))))),
                None => Ok(None),
            };
            if !n.is_list() {
                return one(cx, &n);
            }
            cx.spend(4 * n.len() as u64)?;
            let v: Result<Option<Vec<Expr>>, Stop> = (0..n.len()).map(|k| one(cx, &n.at(k).unwrap())).collect();
            Ok(v?.map(Expr::list))
        })
    }).examples(&[("StringPart[\"abc\",2]", "\"b\"")]),
    f("StringReverse", "the characters in reverse order").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| on_text(cx, &a[0], "StringReverse", |_, s| Ok(Expr::str(s.chars().rev().collect::<String>())))).examples(&[("StringReverse[\"abc\"]", "\"cba\"")]),
    f("StringRepeat", "StringRepeat[s, n] is s n times").args(2, 3).run(Exact, |cx, a| {
        let (Some(n), most) = (a[1].as_i64(), a.get(2).map(|m| m.as_i64())) else { return Ok(Out::Same) };
        if n < 0 || most.is_some_and(|m| m.is_none_or(|m| m < 0)) {
            return cx.refuse(Kind::Input, "A text can be repeated 0, 1, 2, ... times");
        }
        on_text(cx, &a[0], "StringRepeat", |cx, s| {
            let bytes = (s.len() as u64).saturating_mul(n as u64);
            cx.spend(bytes / 8)?;
            let _room = cx.reserve(bytes)?;
            let t = s.repeat(n as usize);
            Ok(Expr::str(match most {
                Some(Some(m)) => t.chars().take(m as usize).collect(),
                _ => t,
            }))
        })
    }).examples(&[("StringRepeat[\"ab\",3]", "\"ababab\"")]),
    f("StringRotateLeft", "moves characters from the beginning to the end").args(1, 2).run(Exact, |cx, a| rotate(cx, a, 1)).examples(&[("StringRotateLeft[\"abc\"]", "\"bca\"")]),
    f("StringRotateRight", "moves characters from the end to the beginning").args(1, 2).run(Exact, |cx, a| rotate(cx, a, -1)).examples(&[("StringRotateRight[\"abc\"]", "\"cab\"")]),
    f("StringPadLeft", "StringPadLeft[s, n, p] makes s n characters long with p in front").args(1, 3).run(Exact, |cx, a| pad(cx, a, true)).examples(&[("StringPadLeft[\"7\",3,\"0\"]", "\"007\"")]),
    f("StringPadRight", "StringPadRight[s, n, p] makes s n characters long with p at the end").args(1, 3).run(Exact, |cx, a| pad(cx, a, false)).examples(&[("StringPadRight[\"ab\",4,\".\"]", "\"ab..\"")]),
    f("StringPartition", "StringPartition[s, n, d] cuts s into pieces of n characters").args(2, 3).run(Exact, |cx, a| {
        let up = a[1].args_if(sym::UP_TO).and_then(|v| v.first()?.as_i64());
        let Some(n) = up.or(a[1].as_i64()) else { return Ok(Out::Same) };
        let Some(d) = a.get(2).map_or(Some(n), |d| d.as_i64()) else { return Ok(Out::Same) };
        if n < 1 || d < 1 {
            return cx.refuse(Kind::Input, "The pieces need a length and a step of at least 1");
        }
        each(cx, a, "StringPartition", &|cx, s| {
            let t = Text::new(cx, s)?;
            let ends = (0..t.len()).step_by(d as usize).map(|k| (k, k.saturating_add(n as usize)));
            let v: Vec<Expr> = ends.filter(|e| up.is_some() || e.1 <= t.len()).map(|e| Expr::str(t.slice(e.0, e.1.min(t.len())))).collect();
            cx.spend((v.len() as u64).saturating_mul(4 + n as u64 / 8))?;
            Ok(Some(Expr::list(v)))
        })
    }).examples(&[("StringPartition[\"abcde\",2]", "{\"ab\",\"cd\"}")]),
    f("StringInsert", "StringInsert[s, t, n] puts t at position n").args(3, 3).run(Exact, |cx, a| {
        let Some(new) = a[1].as_str().map(str::to_string) else { return not_text(cx, &a[1], "StringInsert") };
        let at = if a[2].is_list() { (0..a[2].len()).map(|k| a[2].at(k).unwrap().as_i64()).collect::<Option<Vec<_>>>() } else { a[2].as_i64().map(|n| vec![n]) };
        let Some(at) = at else { return Ok(Out::Same) };
        each(cx, a, "StringInsert", &|cx, s| {
            let t = Text::new(cx, s)?;
            let n = t.len() as i64;
            let mut places = vec![];
            for k in &at {
                let j = if *k > 0 { k - 1 } else { n + 1 + k };
                if *k == 0 || !(0..=n).contains(&j) {
                    return cx.refuse(Kind::Input, format!("There is no position {k} in a text of {n} characters"));
                }
                places.push(j as usize);
            }
            places.sort_unstable();
            cx.spend((new.len() as u64 * places.len() as u64 + s.len() as u64) / 8)?;
            let (mut out, mut from) = (String::new(), 0);
            for p in places {
                out.push_str(t.slice(from, p));
                out.push_str(&new);
                from = p;
            }
            out.push_str(t.slice(from, t.len()));
            Ok(Some(Expr::str(out)))
        })
    }).examples(&[("StringInsert[\"abc\",\"x\",2]", "\"axbc\"")]),
    f("StringReplacePart", "StringReplacePart[s, t, {m, n}] puts t in place of the characters from m to n").args(3, 3).run(Exact, replace_part).examples(&[("StringReplacePart[\"abcd\",\"x\",{2,3}]", "\"axd\"")]),
    f("Characters", "the list of the characters").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| on_text(cx, &a[0], "Characters", |cx, s| {
        let _room = cx.reserve(48 * s.len() as u64)?;
        s.chars().map(|c| cx.spend(8).map(|_| Expr::str(c.to_string()))).collect::<Result<_, Stop>>().map(Expr::list)
    })).examples(&[("Characters[\"abc\"]", "{\"a\",\"b\",\"c\"}")]),
    f("CharacterRange", "CharacterRange[\"a\", \"d\"] is {\"a\", \"b\", \"c\", \"d\"}").args(2, 2).run(Exact, |cx, a| {
        let code = |e: &Expr| e.as_str().filter(|s| s.chars().count() == 1).map(|s| s.chars().next().unwrap() as u32).or_else(|| u32::try_from(e.as_i64()?).ok().filter(|c| char::from_u32(*c).is_some()));
        let (Some(x), Some(y)) = (code(&a[0]), code(&a[1])) else {
            return if a[0].bloom() != 0 || a[1].bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, "CharacterRange needs two characters") };
        };
        cx.spend(8 * y.saturating_sub(x) as u64)?;
        Ok(Out::Done(Expr::list((x..=y).filter_map(char::from_u32).map(|c| Expr::str(c.to_string())).collect())))
    }).examples(&[("CharacterRange[\"a\",\"c\"]", "{\"a\",\"b\",\"c\"}")]),
    f("ToCharacterCode", "the numbers of the characters in Unicode; ToCharacterCode[s, \"UTF-8\"] those of the bytes").args(1, 2).run(Exact, |cx, a| each(cx, a, "ToCharacterCode", &|cx, s| {
        cx.spend(s.len() as u64)?;
        match a.get(1).map_or(Some(Bytes::None), encoding) {
            None => return cx.refuse(Kind::Unsupported, "The encodings here are \"UTF-8\", \"UTF-16\", \"ASCII\", \"ISO8859-1\" and \"Unicode\""),
            Some(Bytes::None) => {}
            Some(Bytes::Utf8) => return Ok(Some(Expr::ints(s.bytes().map(i64::from).collect()))),
            Some(Bytes::Utf16) => return Ok(Some(Expr::ints(s.encode_utf16().map(i64::from).collect()))),
            Some(Bytes::Below(n)) => {
                if let Some(c) = s.chars().find(|c| *c as u32 >= n) {
                    return cx.refuse(Kind::Undefined, format!("The character {c} has no number in this encoding"));
                }
            }
        }
        Ok(Some(Expr::ints(s.chars().map(|c| c as i64).collect())))
    })).examples(&[("ToCharacterCode[\"aé\"]", "{97,233}")]),
    f("FromCharacterCode", "the text made of the characters with these numbers; FromCharacterCode[l, \"UTF-8\"] of bytes").args(1, 2).run(Exact, |cx, a| {
        if a[0].is_list() && a[0].at(0).is_some_and(|x| x.is_list()) {
            return Ok(Out::Eval(Expr::list(a[0].args().iter().map(|x| Expr::call("FromCharacterCode", std::iter::once(x.clone()).chain(a[1..].iter().cloned()).collect())).collect())));
        }
        let Some(by) = a.get(1).map_or(Some(Bytes::None), encoding) else { return cx.refuse(Kind::Unsupported, "The encodings here are \"UTF-8\", \"UTF-16\", \"ASCII\", \"ISO8859-1\" and \"Unicode\"") };
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        cx.spend(2 * a[0].len() as u64)?;
        let v: Vec<Expr> = if a[0].is_list() { (0..a[0].len()).map(|k| a[0].at(k).unwrap()).collect() } else { vec![a[0].clone()] };
        let mut s = String::new();
        if matches!(by, Bytes::Utf8 | Bytes::Utf16) {
            let n: Option<Vec<u16>> = v.iter().map(|x| u16::try_from(x.as_i64()?).ok().filter(|n| by == Bytes::Utf16 || *n < 256)).collect();
            let text = n.and_then(|n| if by == Bytes::Utf16 { String::from_utf16(&n).ok() } else { String::from_utf8(n.iter().map(|n| *n as u8).collect()).ok() });
            return match text {
                Some(t) => Ok(Out::Done(Expr::str(t))),
                None => cx.refuse(Kind::Input, "These numbers are no text in this encoding"),
            };
        }
        for x in &v {
            if let Bytes::Below(n) = by {
                if x.as_i64().is_some_and(|x| x >= n as i64) {
                    return cx.refuse(Kind::Undefined, format!("{x} is no character in this encoding"));
                }
            }
            match x.as_i64().and_then(|n| char::from_u32(u32::try_from(n).ok()?)) {
                Some(c) => s.push(c),
                None if x.bloom() != 0 => return Ok(Out::Same),
                None => return cx.refuse(Kind::Input, format!("There is no character with the number {}", x.text(40).0)),
            }
        }
        Ok(Out::Done(Expr::str(s)))
    }).examples(&[("FromCharacterCode[{72,105}]", "\"Hi\"")]),
    f("ToUpperCase", "the text in capital letters").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| on_text(cx, &a[0], "ToUpperCase", |_, s| Ok(Expr::str(s.to_uppercase())))).examples(&[("ToUpperCase[\"aé\"]", "\"AÉ\"")]),
    f("ToLowerCase", "the text in small letters").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| on_text(cx, &a[0], "ToLowerCase", |_, s| Ok(Expr::str(s.to_lowercase())))).examples(&[("ToLowerCase[\"AbC\"]", "\"abc\"")]),
    f("Capitalize", "the text with a capital letter at the beginning; Capitalize[s, \"AllWords\"] at the beginning of every word").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| match a.get(1).map(|k| k.as_str()) {
        Some(Some("AllWords")) => on_text(cx, &a[0], "Capitalize", |_, s| {
            let (mut out, mut within) = (String::new(), false);
            for c in s.chars() {
                if within || !c.is_alphanumeric() { out.push(c) } else { out.extend(c.to_uppercase()) }
                // The s of "it's" begins no word
                within = c.is_alphanumeric() || within && matches!(c, '\'' | '\u{2019}');
            }
            Ok(Expr::str(out))
        }),
        Some(Some("FirstLetter")) => Ok(Out::Eval(Expr::call("Capitalize", vec![a[0].clone()]))),
        Some(_) => cx.refuse(Kind::Unsupported, "Capitalize knows \"AllWords\" and \"FirstLetter\""),
        None => on_text(cx, &a[0], "Capitalize", |_, s| Ok(Expr::str(first_letter(s, |c| c.to_uppercase().collect())))),
    }).examples(&[("Capitalize[\"it's a dog\",\"AllWords\"]", "\"It's A Dog\""), ("Capitalize[\"abc\"]", "\"Abc\"")]),
    f("Decapitalize", "the text with a small letter at the beginning").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| on_text(cx, &a[0], "Decapitalize", |_, s| Ok(Expr::str(first_letter(s, |c| c.to_lowercase().collect()))))).examples(&[("Decapitalize[\"Abc\"]", "\"abc\"")]),
    f("StringQ", "is it a text?").args(1, 1).run(Exact, |cx, a| Ok(if cx.is_open(&a[0]) { Out::Same } else { Out::Done(Expr::bool(a[0].as_str().is_some())) })).examples(&[("StringQ[\"a\"]", "True"), ("StringQ[1]", "False")]),
    f("LetterQ", "are all characters letters?").args(1, 1).run(Exact, |cx, a| all_are(cx, a, "LetterQ", Named::Letter)).examples(&[("LetterQ[\"ab\"]", "True"), ("LetterQ[\"a1\"]", "False")]),
    f("DigitQ", "are all characters digits?").args(1, 1).run(Exact, |cx, a| all_are(cx, a, "DigitQ", Named::Digit)).examples(&[("DigitQ[\"12\"]", "True")]),
    f("UpperCaseQ", "are all characters capital letters?").args(1, 1).run(Exact, |cx, a| all_are(cx, a, "UpperCaseQ", Named::Upper)).examples(&[("UpperCaseQ[\"AB\"]", "True")]),
    f("LowerCaseQ", "are all characters small letters?").args(1, 1).run(Exact, |cx, a| all_are(cx, a, "LowerCaseQ", Named::Lower)).examples(&[("LowerCaseQ[\"aB\"]", "False")]),
    // Patterns.
    f("StringExpression", "p ~~ q is a text in which q follows p").run(Exact, |cx, a| {
        cx.spend(4 * a.len() as u64)?;
        let mut v: Vec<Expr> = vec![];
        for x in a.iter().flat_map(|x| x.args_of("StringExpression").unwrap_or(std::slice::from_ref(x))) {
            match (v.last_mut().filter(|y| y.as_str().is_some()), x.as_str()) {
                (Some(y), Some(t)) => drop(y.push_str(t)),
                _ => v.push(x.clone()),
            }
        }
        Ok(match v.len() {
            0 => Out::Done(Expr::str("")),
            1 => Out::Done(v.pop().unwrap()),
            _ if v == a => Out::Same,
            _ => Out::Eval(Expr::call("StringExpression", v)),
        })
    }).examples(&[("\"a\"~~\"b\"", "\"ab\"")]),
    f("RegularExpression", "RegularExpression[\"[a-c]+\"] is a pattern in the usual notation"),
    f("DigitCharacter", "one digit from 0 to 9"),
    f("LetterCharacter", "one letter"),
    f("WordCharacter", "one letter or digit"),
    f("WhitespaceCharacter", "one space, tab or line break"),
    f("Whitespace", "one or more spaces, tabs or line breaks"),
    f("PunctuationCharacter", "one punctuation mark"),
    f("HexadecimalCharacter", "one digit from 0 to f"),
    f("NumberString", "a number written with digits"),
    f("WordBoundary", "the beginning or the end of a word"),
    f("StartOfString", "the beginning of the text"),
    f("EndOfString", "the end of the text"),
    f("StartOfLine", "the beginning of a line"),
    f("EndOfLine", "the end of a line"),
    f("StringMatchQ", "StringMatchQ[s, p]: does p match all of s?").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |cx, a| test(cx, a, "StringMatchQ", |p| Re::Seq(vec![Re::At(At::Start), p, Re::At(At::End)]), false)).examples(&[("StringMatchQ[\"a12\",\"a\"~~DigitCharacter..]", "True"), ("StringMatchQ[\"abc\",\"a*\"]", "True")]),
    f("StringContainsQ", "StringContainsQ[s, p]: does p occur in s?").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |cx, a| test(cx, a, "StringContainsQ", |p| p, false)).examples(&[("StringContainsQ[\"abc\",\"b\"]", "True")]),
    f("StringFreeQ", "StringFreeQ[s, p]: does p not occur in s?").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |cx, a| test(cx, a, "StringFreeQ", |p| p, true)).examples(&[("StringFreeQ[\"abc\",\"b\"]", "False")]),
    f("StringStartsQ", "StringStartsQ[s, p]: does s begin with p?").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |cx, a| test(cx, a, "StringStartsQ", |p| Re::Seq(vec![Re::At(At::Start), p]), false)).examples(&[("StringStartsQ[\"abc\",\"a\"]", "True")]),
    f("StringEndsQ", "StringEndsQ[s, p]: does s end with p?").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |cx, a| test(cx, a, "StringEndsQ", |p| Re::Seq(vec![p, Re::At(At::End)]), false)).examples(&[("StringEndsQ[\"abc\",\"c\"]", "True")]),
    f("StringCount", "StringCount[s, p] is how often p occurs in s").args(2, 4).run(Exact, |cx, a| {
        let (a, o) = settings(cx, a, 2, false)?;
        let Some(p) = Pattern::of(cx, &a[1], &o)? else { return Ok(Out::Same) };
        each(cx, a, "StringCount", &|cx, s| {
            let mut n = 0;
            p.matches(cx, s, o.overlaps, usize::MAX, &mut |_, _, _| n += 1)?;
            Ok(Some(Expr::from(n)))
        })
    }).examples(&[("StringCount[\"abab\",\"ab\"]", "2")]),
    f("StringPosition", "StringPosition[s, p] is the list of {start, end} of what matches p").args(2, 5).run(Exact, |cx, a| {
        let (a, o) = settings(cx, a, 2, true)?;
        let Some(p) = Pattern::of(cx, &a[1], &o)? else { return Ok(Out::Same) };
        let Some(n) = most(cx, a.get(2))? else { return Ok(Out::Same) };
        each(cx, a, "StringPosition", &|cx, s| {
            let mut out = vec![];
            // Characters up to a byte, counted once.
            let (mut byte, mut chars) = (0, 0);
            p.matches(cx, s, o.overlaps, n, &mut |_, _, m| {
                let (x, y) = (m[0].unwrap(), m[1].unwrap());
                chars += count(&s[byte..x]) as i64;
                byte = x;
                out.push(Expr::ints(vec![chars + 1, chars + count(&s[x..y]) as i64]));
            })?;
            Ok(Some(Expr::list(out)))
        })
    }).examples(&[("StringPosition[\"abab\",\"ab\"]", "{{1,2},{3,4}}")]),
    f("StringCases", "StringCases[s, p] is the list of the parts of s that match p; p -> e gives e for each").args(2, 5).run(Exact, |cx, a| {
        let (a, o) = settings(cx, a, 2, false)?;
        let Some(p) = Pattern::of(cx, &a[1], &o)? else { return Ok(Out::Same) };
        let Some(n) = most(cx, a.get(2))? else { return Ok(Out::Same) };
        let one = |cx: &mut Cx, s: &str| {
            let mut out = vec![];
            p.matches(cx, s, o.overlaps, n, &mut |s, k, m| out.push(p.value(s, k, m)))?;
            Ok(Some(Expr::list(out)))
        };
        let r = each(cx, a, "StringCases", &one)?;
        Ok(match r {
            Out::Done(v) if p.rules.iter().any(|r| r.is_some()) => Out::Eval(v),
            r => r,
        })
    }).examples(&[("StringCases[\"a1b22\",DigitCharacter..]", "{\"1\",\"22\"}"), ("StringCases[\"a1b2\",x_~~\"2\":>x]", "{\"b\"}")]),
    f("StringReplace", "StringReplace[s, p -> t] puts t in place of p").attrs(OPERATOR_LAST).args(2, 4).run(Exact, replace).examples(&[("StringReplace[\"abcb\",\"b\"->\"X\"]", "\"aXcX\"")]),
    f("StringReplaceList", "StringReplaceList[s, p -> t, n] is the list of the results of putting t in place of p at one place each").args(2, 4).run(Exact, |cx, a| {
        let (a, o) = settings(cx, a, 2, true)?;
        let Some(p) = Pattern::of(cx, &a[1], &o)? else { return Ok(Out::Same) };
        if p.rules.iter().any(|r| r.is_none()) {
            return cx.refuse(Kind::Input, format!("{} is not a rule such as \"a\" -> \"b\"", a[1].text(60).0));
        }
        let Some(n) = most(cx, a.get(2))? else { return Ok(Out::Same) };
        let r = each(cx, a, "StringReplaceList", &|cx, s| {
            let mut out = vec![];
            p.matches(cx, s, o.overlaps, n, &mut |s, k, m| {
                work::spend(s.len() as u64 / 8);
                let (x, y, v) = (&s[..m[0].unwrap()], &s[m[1].unwrap()..], p.value(s, k, m));
                out.push(match v.as_str() {
                    Some(t) => Expr::str(format!("{x}{t}{y}")),
                    None => Expr::call("StringExpression", vec![Expr::str(x), v, Expr::str(y)]),
                });
            })?;
            Ok(Some(Expr::list(out)))
        })?;
        Ok(match r {
            Out::Done(v) if p.rules.iter().flatten().any(|r| r.as_str().is_none()) => Out::Eval(v),
            r => r,
        })
    }).examples(&[("StringReplaceList[\"aba\",\"a\"->\"X\"]", "{\"Xba\",\"abX\"}")]),
    f("StringDelete", "StringDelete[s, p] takes p out of s").attrs(OPERATOR_LAST).args(2, 3).run(Exact, |cx, a| {
        let (a, o) = settings(cx, a, 2, false)?;
        let Some(p) = Pattern::of(cx, &a[1], &o)? else { return Ok(Out::Same) };
        each(cx, a, "StringDelete", &|cx, s| Ok(Some(Expr::str(p.split(cx, s, usize::MAX)?.concat()))))
    }).examples(&[("StringDelete[\"abcb\",\"b\"]", "\"ac\"")]),
    f("StringSplit", "StringSplit[s, p] cuts s at p, or at spaces; StringSplit[s, p -> e] puts e where it was cut").args(1, 4).run(Exact, |cx, a| {
        let (a, o) = settings(cx, a, 1, false)?;
        let white = Expr::sym("Whitespace");
        let Some(p) = Pattern::of(cx, a.get(1).unwrap_or(&white), &o)? else { return Ok(Out::Same) };
        let all = a.get(2).is_some_and(|n| n.is(sym::ALL));
        let Some(n) = (if all { Some(usize::MAX) } else { most(cx, a.get(2))? }) else { return Ok(Out::Same) };
        if n == 0 {
            return cx.refuse(Kind::Input, "A text is cut into at least one piece");
        }
        let r = each(cx, a, "StringSplit", &|cx, s| {
            cx.spend(s.len() as u64 / 8)?;
            let (mut v, mut from) = (vec![], 0);
            p.matches(cx, s, Overlaps::No, n - 1, &mut |s, k, m| {
                v.push(Expr::str(&s[from..m[0].unwrap()]));
                from = m[1].unwrap();
                if p.rules[k].is_some() {
                    v.push(p.value(s, k, m));
                }
            })?;
            v.push(Expr::str(&s[from..]));
            if !all {
                let empty = |x: &Expr| x.as_str() == Some("");
                while v.last().is_some_and(empty) {
                    v.pop();
                }
                let k = v.iter().take_while(|x| empty(x)).count();
                v.drain(..k);
            }
            Ok(Some(Expr::list(v)))
        })?;
        Ok(match r {
            Out::Done(v) if p.rules.iter().any(|r| r.is_some()) => Out::Eval(v),
            r => r,
        })
    }).examples(&[("StringSplit[\"a bc  d\"]", "{\"a\",\"bc\",\"d\"}"), ("StringSplit[\"a,b,,c\",\",\"]", "{\"a\",\"b\",\"\",\"c\"}"), ("StringSplit[\"a7b\",x:DigitCharacter:>x<>\"!\"]", "{\"a\",\"7!\",\"b\"}")]),
    f("StringTrim", "StringTrim[s, p] takes p, or spaces, away from both ends").args(1, 2).run(Exact, |cx, a| {
        let Some(e) = a.get(1) else { return each(cx, a, "StringTrim", &|_, s| Ok(Some(Expr::str(s.trim())))) };
        let o = Settings { fold: false, overlaps: Overlaps::No };
        let mut names = Names::default();
        let Some(p) = compile(cx, e, &mut names, true, 0)? else { return Ok(Out::Same) };
        let start = build(cx, &Re::Seq(vec![Re::At(At::Start), p.clone()]), o.fold)?;
        let end = build(cx, &Re::Seq(vec![p, Re::At(At::End)]), o.fold)?;
        each(cx, a, "StringTrim", &|cx, s| {
            let mut m = Machine::default();
            let from = start.find(s, 0, true, &mut m).map_or(0, |r| r[1].unwrap());
            let to = end.find(&s[from..], 0, false, &mut m).map_or(s.len(), |r| from + r[0].unwrap());
            cx.spend(0)?;
            Ok(Some(Expr::str(&s[from..to])))
        })
    }).examples(&[("StringTrim[\" ab \"]", "\"ab\""), ("StringTrim[\"--ab-\",\"-\"..]", "\"ab\"")]),
    // Reading and writing.
    f("StringRiffle", "StringRiffle[l, s] writes the elements of l with s between them").args(1, usize::MAX).run(Exact, riffle).examples(&[("StringRiffle[{a,1,\"b\"}]", "\"a 1 b\""), ("StringRiffle[{1,2},{\"(\",\", \",\")\"}]", "\"(1, 2)\"")]),
    f("ToString", "ToString[e] is the text that shows e").args(1, 2).run(Exact, |cx, a| {
        let quoted = match a.get(1).and_then(|f| f.as_sym()).map(|s| s.name()) {
            _ if a.len() == 1 => false,
            Some("InputForm") => true,
            Some("OutputForm" | "StandardForm" | "TraditionalForm") => false,
            // `FullForm[e]` and `TeXForm[e]` say how they are written.
            Some(f @ ("FullForm" | "TeXForm")) => return Ok(Out::Done(Expr::str(written(cx, &Expr::call(f, vec![a[0].clone()]), false)?))),
            _ => return cx.refuse(Kind::Unsupported, "ToString writes InputForm, OutputForm, FullForm or TeXForm here"),
        };
        Ok(Out::Done(Expr::str(written(cx, &a[0], quoted)?)))
    }).examples(&[("ToString[x^2]", "\"x^2\""), ("ToString[{\"a\",1}]", "\"{a, 1}\"")]),
    f("InputForm", "InputForm[e] shows e as it can be typed"),
    f("OutputForm", "OutputForm[e] shows e as text for a person"),
    f("StandardForm", "StandardForm[e] shows e as formulas are shown here"),
    f("TraditionalForm", "TraditionalForm[e] shows e as formulas are shown here"),
    f("FullForm", "FullForm[e] shows e as programs see it: FullForm[a + b] is written Plus[a, b]"),
    f("TeXForm", "TeXForm[e] shows e as it is typed in LaTeX"),
    f("Short", "Short[e, n] shows about n lines of e"),
    f("ToExpression", "ToExpression[s] is the value of what the text s says; ToExpression[s, TeXForm] reads LaTeX").attrs(ACTS).args(1, 3).run(Exact, |cx, a| {
        if a[0].is_list() {
            return Ok(Out::Eval(Expr::list((0..a[0].len()).map(|k| Expr::call("ToExpression", std::iter::once(a[0].at(k).unwrap()).chain(a[1..].iter().cloned()).collect())).collect())));
        }
        let Some(s) = a[0].as_str() else { return if a[0].bloom() != 0 { Ok(Out::Same) } else { Ok(Out::Eval(a[0].clone())) } };
        cx.spend(16 * s.len() as u64)?;
        let tex = match a.get(1).map(|f| f.as_sym().map(|f| f.name())) {
            None | Some(Some("InputForm" | "StandardForm" | "OutputForm")) => None,
            Some(Some("TeXForm")) => Some(super::words::from_tex(s).or_else(|e| cx.refuse(Kind::Input, format!("{} cannot be read: {e}", a[0].text(60).0)))?),
            Some(_) => return cx.refuse(Kind::Unsupported, "ToExpression reads InputForm and TeXForm here"),
        };
        let s = tex.as_deref().unwrap_or(s);
        let e = quod_expr::parse(s).or_else(|e| cx.refuse(Kind::Input, format!("{} cannot be read: {}", a[0].text(60).0, e.msg)))?;
        Ok(Out::Eval(match a.get(2) {
            Some(h) => Expr::apply(h.clone(), vec![e]),
            None => e,
        }))
    }).examples(&[("ToExpression[\"1+2\"]", "3"), ("ToExpression[\"\\\\frac{a}{4}\",TeXForm]", "a/4")]),
    f("SyntaxQ", "can the text be read as an expression?").args(1, 1).run(Exact, |cx, a| {
        let Some(s) = a[0].as_str() else { return not_text(cx, &a[0], "SyntaxQ") };
        cx.spend(16 * s.len() as u64)?;
        Ok(Out::Done(Expr::bool(quod_expr::parse(s).is_ok())))
    }).examples(&[("SyntaxQ[\"1+\"]", "False")]),
    f("StringForm", "StringForm[\"`1` and `2`\", a, b] is a text with places for a and b"),
    f("StringTemplate", "StringTemplate[\"`1` and `x`\"][a, <|\"x\" -> b|>] fills the places in the text; a program stands between <* and *>").attrs(ACTS).on_head(|cx, h, a| {
        let [t] = h.args() else { return Ok(Out::Same) };
        let Some(t) = t.as_str() else { return Ok(Out::Same) };
        Ok(Out::Done(Expr::str(fill(cx, t, a)?)))
    }).examples(&[("StringTemplate[\"`` is `x`\"][a,<|\"x\"->1|>]", "\"a is 1\""), ("StringTemplate[\"twice `1` is <*2 #*>\"][4]", "\"twice 4 is 8\"")]),
    f("TemplateApply", "TemplateApply[t, {a, b}] fills the places in the template t").attrs(ACTS).args(1, 2).run(Exact, |cx, a| {
        let Some(t) = a[0].as_str().or_else(|| a[0].args_of("StringTemplate")?.first()?.as_str()) else { return not_text(cx, &a[0], "TemplateApply") };
        let v = match a.get(1) {
            None => vec![],
            Some(l) if l.is_list() => (0..l.len()).map(|k| l.at(k).unwrap()).collect(),
            Some(x) => vec![x.clone()],
        };
        Ok(Out::Done(Expr::str(fill(cx, t, &v)?)))
    }).examples(&[("TemplateApply[\"`a`+``\",{2,<|\"a\"->1|>}]", "\"1+2\"")]),
    f("EditDistance", "how many characters have to be put in, taken out or changed").args(2, 2).run(Exact, |cx, a| {
        let Some((x, y)) = both(cx, a, "EditDistance")? else { return Ok(Out::Same) };
        let mut row: Vec<usize> = (0..=y.len()).collect();
        for (i, p) in x.iter().enumerate() {
            cx.spend(2 + y.len() as u64)?;
            let mut last = std::mem::replace(&mut row[0], i + 1);
            for (j, q) in y.iter().enumerate() {
                let new = (last + (p != q) as usize).min(row[j] + 1).min(row[j + 1] + 1);
                last = std::mem::replace(&mut row[j + 1], new);
            }
        }
        Ok(Out::Done(Expr::from(row[y.len()] as i64)))
    }).examples(&[("EditDistance[\"kitten\",\"sitting\"]", "3")]),
    f("HammingDistance", "in how many places two texts of the same length differ").args(2, 2).run(Exact, |cx, a| {
        let Some((x, y)) = both(cx, a, "HammingDistance")? else { return Ok(Out::Same) };
        if x.len() != y.len() {
            return cx.refuse(Kind::Input, format!("These do not have the same length: {} and {}", x.len(), y.len()));
        }
        Ok(Out::Done(Expr::from(x.iter().zip(&y).filter(|p| p.0 != p.1).count() as i64)))
    }).examples(&[("HammingDistance[\"abc\",\"abd\"]", "1")]),
];

#[derive(Clone, Copy, PartialEq)]
enum Bytes {
    None,
    Utf8,
    Utf16,
    /// As in Unicode, up to a number.
    Below(u32),
}
fn encoding(e: &Expr) -> Option<Bytes> {
    Some(match &*e.as_str()?.to_lowercase().replace(['-', '_', ' '], "") {
        "unicode" => Bytes::None,
        "utf8" => Bytes::Utf8,
        "utf16" => Bytes::Utf16,
        "ascii" | "printableascii" => Bytes::Below(128),
        "iso88591" | "latin1" | "isolatin1" => Bytes::Below(256),
        _ => return None,
    })
}
// ---------- text and its characters ----------
fn count(s: &str) -> usize {
    work::spend(s.len() as u64 / 32);
    if s.is_ascii() { s.len() } else { s.chars().count() }
}
/// A text with the places of its characters. For plain ASCII they are the bytes.
struct Text<'a> {
    s: &'a str,
    at: Option<Vec<u32>>,
}
impl<'a> Text<'a> {
    fn new(cx: &Cx, s: &'a str) -> Result<Text<'a>, Stop> {
        cx.spend(s.len() as u64 / 32)?;
        if s.is_ascii() {
            return Ok(Text { s, at: None });
        }
        cx.spend(s.len() as u64)?;
        if s.len() > u32::MAX as usize {
            return cx.refuse(Kind::Budget, "This text is too long");
        }
        Ok(Text { s, at: Some(s.char_indices().map(|x| x.0 as u32).chain([s.len() as u32]).collect()) })
    }
    fn len(&self) -> usize {
        self.at.as_ref().map_or(self.s.len(), |v| v.len() - 1)
    }
    /// Characters from `a` up to `b`, which is not among them.
    fn slice(&self, a: usize, b: usize) -> &'a str {
        match &self.at {
            None => &self.s[a..b],
            Some(v) => &self.s[v[a] as usize..v[b] as usize],
        }
    }
}
fn not_text<T: From<Same>>(cx: &Cx, e: &Expr, name: &str) -> Result<T, Stop> {
    // A call with a name in it may still become a text.
    if e.bloom() != 0 && !e.is_list() {
        return Ok(Same.into());
    }
    cx.refuse(Kind::Input, format!("{name} needs a text in quotes, and {} is not one", e.text(60).0))
}
struct Same;
impl From<Same> for Out {
    fn from(_: Same) -> Out {
        Out::Same
    }
}
fn on_text(cx: &mut Cx, e: &Expr, name: &str, f: impl FnOnce(&Cx, &str) -> Result<Expr, Stop>) -> R {
    let Some(s) = e.as_str() else { return not_text(cx, e, name) };
    cx.spend(s.len() as u64 / 8)?;
    f(cx, s).map(Out::Done)
}
type Each<'a> = &'a dyn Fn(&mut Cx, &str) -> Result<Option<Expr>, Stop>;
/// `f` of the first argument, or of each text in it if it is a list. `None`: the other arguments are not known yet.
fn each(cx: &mut Cx, a: &[Expr], name: &str, f: Each) -> R {
    let e = &a[0];
    if !e.is_list() {
        let Some(s) = e.as_str() else { return not_text(cx, e, name) };
        return Ok(f(cx, s)?.map_or(Out::Same, Out::Done));
    }
    let mut out = Vec::with_capacity(e.len());
    for k in 0..e.len() {
        cx.spend(4)?;
        let x = e.at(k).unwrap();
        let Some(s) = x.as_str() else { return not_text(cx, &x, name) };
        let Some(r) = f(cx, s)? else { return Ok(Out::Same) };
        out.push(r);
    }
    Ok(Out::Done(pack(out)))
}
fn join(cx: &mut Cx, a: &[Expr]) -> R {
    let mut out = String::new();
    let mut todo: Vec<(&[Expr], usize)> = vec![(a, 0)];
    let _room = cx.reserve(a.iter().map(|x| x.as_str().map_or(0, |s| s.len() as u64)).sum())?;
    while let Some((v, k)) = todo.pop() {
        for i in k..v.len() {
            cx.spend(2)?;
            if v[i].is_list() {
                todo.push((v, i + 1));
                todo.push((v[i].args(), 0));
                break;
            }
            let Some(s) = v[i].as_str() else { return not_text(cx, &v[i], "Joining texts") };
            cx.spend(s.len() as u64 / 8)?;
            out.push_str(s);
        }
    }
    Ok(Out::Done(Expr::str(out)))
}
fn pieces(cx: &mut Cx, a: &[Expr], name: &str, take: bool) -> R {
    let spec = a[1].clone();
    each(cx, a, name, &|cx, s| {
        let t = Text::new(cx, s)?;
        let one = |cx: &Cx, e: &Expr| {
            let Some(r) = run(cx, e, t.len())? else { return Ok(None) };
            Ok(Some(Expr::str(match (take, r.step) {
                (true, 1) => t.slice(r.from as usize, r.from as usize + r.len).to_string(),
                (true, _) => {
                    cx.spend(r.len as u64)?;
                    r.iter().map(|k| t.slice(k, k + 1)).collect()
                }
                (false, 1) => t.slice(0, r.from as usize).to_string() + t.slice(r.from as usize + r.len, t.len()),
                (false, _) => {
                    cx.spend(4 * (r.len + t.len()) as u64)?;
                    let out: std::collections::HashSet<usize> = r.iter().collect();
                    (0..t.len()).filter(|k| !out.contains(k)).map(|k| t.slice(k, k + 1)).collect()
                }
            })))
        };
        // Several pieces at once.
        if take && spec.is_list() && spec.len() > 0 && spec.at(0).unwrap().as_i64().is_none() {
            let v: Result<Option<Vec<Expr>>, Stop> = (0..spec.len()).map(|k| one(cx, &spec.at(k).unwrap())).collect();
            return Ok(v?.map(Expr::list));
        }
        one(cx, &spec)
    })
}
fn rotate(cx: &mut Cx, a: &[Expr], sign: i128) -> R {
    let Some(n) = a.get(1).map_or(Some(1), |n| n.as_i64()) else { return Ok(Out::Same) };
    each(cx, a, "Rotating a text", &|cx, s| {
        let t = Text::new(cx, s)?;
        let k = if t.len() == 0 { 0 } else { (n as i128 * sign).rem_euclid(t.len() as i128) as usize };
        Ok(Some(Expr::str(t.slice(k, t.len()).to_string() + t.slice(0, k))))
    })
}
fn pad(cx: &mut Cx, a: &[Expr], left: bool) -> R {
    let fill: Vec<char> = match a.get(2) {
        None => vec![' '],
        Some(p) => match p.as_str() {
            Some("") => return cx.refuse(Kind::Input, "There is nothing to fill the text up with"),
            Some(p) => p.chars().collect(),
            None => return not_text(cx, p, "Filling up a text"),
        },
    };
    let n = match a.get(1) {
        Some(n) => match n.as_i64() {
            Some(n) if n >= 0 => n as usize,
            Some(_) => return cx.refuse(Kind::Input, "A text cannot have fewer than 0 characters"),
            None => return Ok(Out::Same),
        },
        // As long as the longest.
        None => (0..if a[0].is_list() { a[0].len() } else { 0 }).filter_map(|k| a[0].at(k)?.as_str().map(count)).max().unwrap_or(0),
    };
    let _room = cx.reserve(4 * n as u64)?;
    each(cx, a, "Filling up a text", &|cx, s| {
        let t = Text::new(cx, s)?;
        cx.spend(n as u64 / 4)?;
        let len = t.len();
        if n <= len {
            return Ok(Some(Expr::str(if left { t.slice(len - n, len) } else { t.slice(0, n) })));
        }
        // The filling is laid out from the text, as in PadLeft and PadRight.
        let m = fill.len();
        Ok(Some(Expr::str(if left {
            (0..n - len).map(|i| fill[(i + m * n - n) % m]).collect::<String>() + s
        } else {
            s.to_string() + &(len..n).map(|i| fill[i % m]).collect::<String>()
        })))
    })
}
fn replace_part(cx: &mut Cx, a: &[Expr]) -> R {
    let one = |e: &Expr| if e.is_list() && e.len() == 2 { Some((e.at(0)?.as_i64()?, e.at(1)?.as_i64()?)) } else { None };
    let spans: Option<Vec<(i64, i64)>> = one(&a[2]).map(|s| vec![s]).or_else(|| if a[2].is_list() { (0..a[2].len()).map(|k| one(&a[2].at(k)?)).collect() } else { None });
    let Some(spans) = spans else { return if a[2].bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{} is not {{start, end}}", a[2].text(60).0)) } };
    let new: Vec<Expr> = if a[1].is_list() { (0..a[1].len()).map(|k| a[1].at(k).unwrap()).collect() } else { vec![a[1].clone(); spans.len()] };
    if new.len() != spans.len() {
        return cx.refuse(Kind::Input, format!("There are {} places and {} texts for them", spans.len(), new.len()));
    }
    if let Some(x) = new.iter().find(|x| x.as_str().is_none()) {
        return not_text(cx, x, "StringReplacePart");
    }
    each(cx, a, "StringReplacePart", &|cx, s| {
        let t = Text::new(cx, s)?;
        let n = t.len() as i64;
        cx.spend(16 * spans.len() as u64)?;
        let mut v = vec![];
        for ((x, y), new) in spans.iter().zip(&new) {
            let (i, j) = (if *x < 0 { n + x } else { x - 1 }, if *y < 0 { n + y + 1 } else { *y });
            if i < 0 || j > n || j < i {
                return cx.refuse(Kind::Input, format!("There are no characters from {x} to {y} in a text of {n}"));
            }
            v.push((i as usize, j as usize, new.as_str().unwrap()));
        }
        v.sort_by_key(|x| (x.0, x.1));
        if v.windows(2).any(|w| w[1].0 < w[0].1) {
            return cx.refuse(Kind::Input, "These places overlap");
        }
        let (mut out, mut from) = (String::new(), 0);
        for (i, j, new) in v {
            out.push_str(t.slice(from, i));
            out.push_str(new);
            from = j;
        }
        out.push_str(t.slice(from, t.len()));
        Ok(Some(Expr::str(out)))
    })
}
fn first_letter(s: &str, f: impl Fn(char) -> String) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |x| f(x) + c.as_str())
}
fn all_are(cx: &mut Cx, a: &[Expr], name: &str, n: Named) -> R {
    each(cx, a, name, &|cx, s| {
        cx.spend(s.len() as u64 / 4)?;
        Ok(Some(Expr::bool(s.chars().all(|c| n.has(c)))))
    })
}
/// The characters of two texts, or the elements of two lists.
fn both(cx: &mut Cx, a: &[Expr], name: &str) -> Result<Option<(Vec<Expr>, Vec<Expr>)>, Stop> {
    let one = |e: &Expr| match e.as_str() {
        Some(s) => Some(s.chars().map(|c| Expr::from(c as i64)).collect::<Vec<_>>()),
        None => e.is_list().then(|| (0..e.len()).map(|k| e.at(k).unwrap()).collect()),
    };
    match (one(&a[0]), one(&a[1])) {
        (Some(x), Some(y)) => {
            cx.spend((x.len() + y.len()) as u64)?;
            Ok(Some((x, y)))
        }
        (x, _) => {
            let e = &a[x.is_some() as usize];
            if cx.is_open(e) { Ok(None) } else { cx.refuse(Kind::Input, format!("{name} compares two texts or two lists, and {} is neither", e.text(60).0)) }
        }
    }
}

// ---------- patterns ----------
#[derive(Clone, Copy)]
struct Settings {
    fold: bool,
    overlaps: Overlaps,
}
/// Where the search goes on after a match: behind it, one character after its beginning, or there after all other ends of it.
#[derive(Clone, Copy, PartialEq)]
enum Overlaps {
    No,
    Yes,
    All,
}
/// The options at the end, after at least `least` other arguments.
fn settings<'a>(_: &Cx, a: &'a [Expr], least: usize, overlaps: bool) -> Result<(&'a [Expr], Settings), Stop> {
    let mut o = Settings { fold: false, overlaps: if overlaps { Overlaps::Yes } else { Overlaps::No } };
    let mut n = a.len();
    while n > least {
        let Some([k, v]) = a[n - 1].args_if(sym::RULE) else { break };
        match (k.as_sym().map(|s| s.name()), v.is(sym::TRUE), v.is(sym::FALSE) || v.is(sym::ALL)) {
            (Some("IgnoreCase"), yes, no) if yes || no => o.fold = yes,
            (Some("Overlaps"), yes, no) if yes || no => {
                o.overlaps = if yes { Overlaps::Yes } else if v.is(sym::ALL) { Overlaps::All } else { Overlaps::No };
            }
            _ => break,
        }
        n -= 1;
    }
    Ok((&a[..n], o))
}
fn most(cx: &Cx, e: Option<&Expr>) -> Result<Option<usize>, Stop> {
    match e.map(|e| (e.as_i64(), e.is(sym::INFINITY))) {
        None | Some((_, true)) => Ok(Some(usize::MAX)),
        Some((Some(n), _)) if n >= 0 => Ok(Some(n as usize)),
        _ if e.is_some_and(|e| e.bloom() != 0) => Ok(None),
        _ => cx.refuse(Kind::Input, "How many are wanted has to be 0, 1, 2, ..."),
    }
}
#[derive(Default)]
struct Names {
    /// The name with the number of its group.
    known: Vec<(Sym, u32)>,
    groups: u32,
    /// `(?i)` was seen.
    fold: bool,
}
fn build(cx: &Cx, re: &Re, fold: bool) -> Result<Regex, Stop> {
    let r = Regex::new(re, fold).or_else(|e| cx.refuse(Kind::Unsupported, e));
    cx.spend(0)?;
    r
}
/// What a pattern written with `~~` and its relatives means. `None`: it has names in it that may still get a value.
fn compile(cx: &Cx, e: &Expr, names: &mut Names, greedy: bool, deep: u32) -> Result<Option<Re>, Stop> {
    cx.spend(4)?;
    if deep > 100 {
        return cx.refuse(Kind::Unsupported, "This pattern is nested too deeply");
    }
    if let Some(s) = e.as_str() {
        cx.spend(s.len() as u64)?;
        return Ok(Some(Re::text(s)));
    }
    let set = |n| Some(Re::Set(Set::of(n)));
    let many = |r: Re, lo, hi| Some(Re::Many(Box::new(r), lo, hi, greedy));
    if let Some(s) = e.as_sym() {
        return Ok(match s.name() {
            "DigitCharacter" => set(Named::Digit),
            "LetterCharacter" => set(Named::Letter),
            "WordCharacter" => set(Named::Alnum),
            "WhitespaceCharacter" => set(Named::Space),
            "Whitespace" => many(Re::Set(Set::of(Named::Space)), 1, None),
            "PunctuationCharacter" => set(Named::Punct),
            "HexadecimalCharacter" => set(Named::Hex),
            "WordBoundary" => Some(Re::At(At::Word)),
            "StartOfString" => Some(Re::At(At::Start)),
            "EndOfString" => Some(Re::At(At::End)),
            "StartOfLine" => Some(Re::At(At::LineStart)),
            "EndOfLine" => Some(Re::At(At::LineEnd)),
            "NumberString" => Some(regex::read(r"(?:[+-])?(?:\d+(?:\.\d*)?|\.\d+)", 0).expect("a sound pattern").0),
            _ if cx.is_built_in(s) => return cx.refuse(Kind::Input, format!("{s} is not a pattern for text")),
            _ => None,
        });
    }
    let a = e.args();
    let all = |v: &[Expr], names: &mut Names| v.iter().map(|x| compile(cx, x, names, greedy, deep + 1)).collect::<Result<Option<Vec<Re>>, Stop>>();
    let range = |a: &[Expr], lo: u32| -> Option<(u32, Option<u32>)> {
        let n = |e: &Expr| u32::try_from(e.as_i64()?).ok().filter(|n| *n <= 1000);
        match a {
            [] => Some((lo, None)),
            [e] if e.is_list() => match e.args() {
                [k] => Some((n(k)?, Some(n(k)?))),
                [a, b] if b.is(sym::INFINITY) => Some((n(a)?, None)),
                [a, b] => Some((n(a)?, Some(n(b)?))),
                _ => None,
            },
            [e] => Some((lo, Some(n(e)?))),
            _ => None,
        }
    };
    Ok(match (e.head_sym().map_or("", |s| s.name()), a) {
        ("StringExpression", v) => all(v, names)?.map(Re::Seq),
        // A list inside of a pattern means one of its elements, as a list of patterns does
        ("Alternatives" | "List", v) if !v.is_empty() => {
            // The names inside belong to one of them each, so they are read with the same numbers.
            let Some(v) = all(v, names)? else { return Ok(None) };
            let sets: Option<Vec<Set>> = v.iter().map(single).collect();
            match sets.filter(|s| s.iter().all(|s| !s.not)) {
                Some(s) => Some(Re::Set(Set { not: false, ranges: s.iter().flat_map(|s| s.ranges.clone()).collect(), named: s.iter().flat_map(|s| s.named.clone()).collect() })),
                None => Some(Re::Alt(v)),
            }
        }
        ("Pattern", [x, p]) => {
            let Some(s) = x.as_sym() else { return cx.refuse(Kind::Input, format!("{} is not a pattern for text", e.text(60).0)) };
            if let Some(k) = names.known.iter().find(|k| k.0 == s) {
                return Ok(Some(Re::Same(k.1)));
            }
            names.groups += 1;
            let n = names.groups;
            names.known.push((s, n));
            compile(cx, p, names, greedy, deep + 1)?.map(|r| Re::Group(n, Box::new(r)))
        }
        ("Blank", []) => Some(Re::Set(Set::any())),
        ("BlankSequence", []) => many(Re::Set(Set::any()), 1, None),
        ("BlankNullSequence", []) => many(Re::Set(Set::any()), 0, None),
        ("Repeated" | "RepeatedNull", [p, n @ ..]) => {
            let Some((lo, hi)) = range(n, (e.head_name() == Some("Repeated")) as u32) else { return cx.refuse(Kind::Input, "A repetition needs numbers up to 1000") };
            compile(cx, p, names, greedy, deep + 1)?.and_then(|r| many(r, lo, hi))
        }
        ("Shortest", [p]) => compile(cx, p, names, false, deep + 1)?,
        ("Longest", [p]) => compile(cx, p, names, true, deep + 1)?,
        ("HoldPattern", [p]) => compile(cx, p, names, greedy, deep + 1)?,
        ("Except", [p]) => match compile(cx, p, names, greedy, deep + 1)? {
            None => None,
            Some(r) => match single(&r) {
                Some(s) => Some(Re::Set(Set { not: !s.not, ..s })),
                None => return cx.refuse(Kind::Unsupported, "Except needs a pattern for one character here"),
            },
        },
        ("PatternTest", [p, f]) => {
            let n = match f.as_sym().map(|s| s.name()) {
                Some("LetterQ") => Named::Letter,
                Some("DigitQ") => Named::Digit,
                Some("UpperCaseQ") => Named::Upper,
                Some("LowerCaseQ") => Named::Lower,
                _ => return cx.refuse(Kind::Unsupported, "Patterns for text can test for LetterQ, DigitQ, UpperCaseQ and LowerCaseQ. For other tests use Select on the result of StringCases"),
            };
            fn put(r: Re, n: Named) -> Option<Re> {
                Some(match r {
                    Re::Set(s) if s == Set::any() => Re::Set(Set::of(n)),
                    Re::Many(r, lo, hi, g) => Re::Many(Box::new(put(*r, n)?), lo, hi, g),
                    Re::Group(k, r) => Re::Group(k, Box::new(put(*r, n)?)),
                    _ => return None,
                })
            }
            match compile(cx, p, names, greedy, deep + 1)?.map(|r| put(r, n)) {
                Some(None) => return cx.refuse(Kind::Unsupported, "Such a test works on _, __ and ___ here"),
                r => r.flatten(),
            }
        }
        ("RegularExpression", [s]) if s.as_str().is_some() => {
            let (r, fold, groups) = regex::read(s.as_str().unwrap(), names.groups).or_else(|e| cx.refuse(Kind::Input, format!("The regular expression {} cannot be used: {e}", s.text(60).0)))?;
            if names.groups > 0 && matches_same(&r) {
                return cx.refuse(Kind::Unsupported, "References such as \\1 work only in a regular expression that stands alone");
            }
            names.groups = groups;
            names.fold |= fold;
            Some(r)
        }
        _ if cx.is_open(e) || e.head_sym().is_some_and(|s| !cx.is_built_in(s)) && e.flags() & flag::PATTERN == 0 => None,
        _ => return cx.refuse(Kind::Unsupported, format!("{} is not supported as a pattern for text", e.text(60).0)),
    })
}
fn matches_same(r: &Re) -> bool {
    match r {
        Re::Same(_) => true,
        Re::Seq(v) | Re::Alt(v) => v.iter().any(matches_same),
        Re::Many(r, ..) | Re::Group(_, r) | Re::Keep(r) | Re::Look { re: r, .. } => matches_same(r),
        _ => false,
    }
}
/// The characters that `r` stands for, if it always matches one.
fn single(r: &Re) -> Option<Set> {
    match r {
        Re::Set(s) => Some(s.clone()),
        Re::Seq(v) if v.len() == 1 => single(&v[0]),
        _ => None,
    }
}
/// One or several patterns, each perhaps with what a match is replaced by.
struct Pattern {
    re: Regex,
    /// Which one matched is seen from its group.
    tags: Vec<u32>,
    rules: Vec<Option<Expr>>,
    /// Does $1 stand for the first group, as it does for a regular expression without named parts?
    fills: Vec<bool>,
}
impl Pattern {
    fn of(cx: &Cx, e: &Expr, o: &Settings) -> Result<Option<Pattern>, Stop> {
        let list: Vec<Expr> = if e.is_list() { (0..e.len()).map(|k| e.at(k).unwrap()).collect() } else { vec![e.clone()] };
        let (mut names, mut all, mut tags, mut rules, mut fills) = (Names::default(), vec![], vec![], vec![], vec![]);
        for e in &list {
            let (p, r) = match (e.head_sym(), e.args()) {
                (Some(sym::RULE | sym::RULE_DELAYED), [p, r]) => (p, Some(r.clone())),
                _ => (e, None),
            };
            let several = list.len() > 1;
            if several {
                // Names of one rule are no matter of the next.
                names.known.iter_mut().for_each(|k| k.0 = sym::NULL);
                names.groups += 1;
                tags.push(names.groups);
            } else {
                tags.push(0);
            }
            let from = names.known.len();
            let Some(re) = compile(cx, p, &mut names, true, 0)? else { return Ok(None) };
            all.push(if several { Re::Group(tags[tags.len() - 1], Box::new(re)) } else { re });
            fills.push(names.known.len() == from && p.any(&mut |t| t.head_name() == Some("RegularExpression")));
            rules.push(r.map(|r| {
                // The names in what it is replaced by get the numbers of their groups.
                names.known[from..].iter().fold(r, |r, (s, n)| r.subst_raw(&Expr::symbol(*s), &Expr::fn2(sym::SLOTS, Expr::from(*n as i64), Expr::null())))
            }));
        }
        let re = if all.len() == 1 { all.pop().expect("one") } else { Re::Alt(all) };
        Ok(Some(Pattern { re: build(cx, &re, o.fold || names.fold)?, tags, rules, fills }))
    }
    /// Calls `f` for each match with the text, the number of the pattern, and the places of its groups.
    fn matches(&self, cx: &Cx, s: &str, overlaps: Overlaps, most: usize, f: &mut dyn FnMut(&str, usize, &[Option<usize>])) -> Result<(), Stop> {
        let mut m = Machine::default();
        let (mut from, mut n) = (0, 0);
        while n < most {
            let r = self.re.find(s, from, false, &mut m);
            // Without budget a match may have been missed.
            cx.spend(2)?;
            let Some(r) = r else { break };
            let (a, b) = (r[0].unwrap(), r[1].unwrap());
            let which = |r: &[Option<usize>]| self.tags.iter().position(|t| *t == 0 || r[2 * *t as usize + 1].is_some()).unwrap_or(0);
            if overlaps == Overlaps::All {
                for r in self.re.ends(s, a, &mut m) {
                    if n < most {
                        f(s, which(&r), &r);
                        n += 1;
                    }
                }
                cx.spend(2)?;
            } else {
                f(s, which(&r), &r);
                n += 1;
            }
            let next = |k: usize| s[k..].chars().next().map(|c| k + c.len_utf8());
            from = match if overlaps != Overlaps::No || a == b { next(a) } else { Some(b) } {
                Some(k) => k,
                None => break,
            };
        }
        Ok(())
    }
    /// What the match stands for: its text, or what the rule says.
    fn value(&self, s: &str, k: usize, m: &[Option<usize>]) -> Expr {
        let part = |n: usize| match (m.get(2 * n).copied().flatten(), m.get(2 * n + 1).copied().flatten()) {
            (Some(a), Some(b)) => &s[a..b],
            _ => "",
        };
        let Some(r) = &self.rules[k] else { return Expr::str(part(0)) };
        let filled = |e: &Expr| {
            let t = e.as_str().filter(|t| self.fills[k] && t.contains('$'))?;
            let base = self.tags[k] as usize;
            let (mut out, mut c) = (String::new(), t.chars().peekable());
            while let Some(x) = c.next() {
                match c.peek().and_then(|d| d.to_digit(10)).filter(|_| x == '$') {
                    Some(0) => out.push_str(part(0)),
                    Some(d) => out.push_str(part(base + d as usize)),
                    None => {
                        out.push(x);
                        continue;
                    }
                }
                c.next();
            }
            Some(Expr::str(out))
        };
        if r.is_atom() {
            return filled(r).unwrap_or_else(|| r.clone());
        }
        let known = |e: &Expr| match e.args_if(sym::SLOTS) {
            Some([n, _]) => Some(Expr::str(part(n.as_i64()? as usize))),
            _ => filled(e),
        };
        r.rebuild_with(&known, &mut |e| e)
    }
    /// The text between the matches, of which there are at most `n`.
    fn split(&self, cx: &Cx, s: &str, n: usize) -> Result<Vec<String>, Stop> {
        cx.spend(s.len() as u64 / 8)?;
        let (mut out, mut from) = (vec![], 0);
        self.matches(cx, s, Overlaps::No, n, &mut |s, _, m| {
            out.push(s[from..m[0].unwrap()].to_string());
            from = m[1].unwrap();
        })?;
        out.push(s[from..].to_string());
        Ok(out)
    }
}
fn test(cx: &mut Cx, a: &[Expr], name: &str, frame: fn(Re) -> Re, not: bool) -> R {
    let (a, o) = settings(cx, a, 2, false)?;
    if a.len() != 2 {
        return cx.refuse(Kind::Input, format!("{name} takes a text and a pattern"));
    }
    let list: Vec<Expr> = if a[1].is_list() { a[1].args().to_vec() } else { vec![a[1].clone()] };
    let (mut names, mut all) = (Names::default(), vec![]);
    for e in &list {
        // In a text given to StringMatchQ, * stands for anything and @ for characters that are not capital letters.
        if let Some(s) = e.as_str().filter(|s| name == "StringMatchQ" && s.contains(['*', '@', '\\'])) {
            let (mut v, mut c) = (vec![], s.chars());
            while let Some(x) = c.next() {
                v.push(match x {
                    '*' => Re::Many(Box::new(Re::Set(Set::any())), 0, None, true),
                    '@' => Re::Many(Box::new(Re::Set(Set { not: true, ..Set::of(Named::Upper) })), 1, None, true),
                    '\\' => Re::Set(Set::one(c.next().unwrap_or('\\'))),
                    x => Re::Set(Set::one(x)),
                });
            }
            all.push(Re::Seq(v));
            continue;
        }
        let Some(re) = compile(cx, e, &mut names, true, 0)? else { return Ok(Out::Same) };
        all.push(re);
    }
    let re = build(cx, &frame(if all.len() == 1 { all.pop().expect("one") } else { Re::Alt(all) }), o.fold || names.fold)?;
    each(cx, a, name, &|cx, s| {
        let yes = re.find(s, 0, false, &mut Machine::default()).is_some();
        cx.spend(2)?;
        Ok(Some(Expr::bool(yes != not)))
    })
}
fn replace(cx: &mut Cx, a: &[Expr]) -> R {
    let (a, o) = settings(cx, a, 2, false)?;
    if a.len() < 2 {
        return cx.refuse(Kind::Input, "StringReplace needs a text and rules such as \"a\" -> \"b\"");
    }
    let Some(p) = Pattern::of(cx, &a[1], &o)? else { return Ok(Out::Same) };
    if p.rules.iter().any(|r| r.is_none()) && !(a[1].is_list() && a[1].len() == 0) {
        return cx.refuse(Kind::Input, format!("{} is not a rule such as \"a\" -> \"b\"", a[1].text(60).0));
    }
    let Some(n) = most(cx, a.get(2))? else { return Ok(Out::Same) };
    if a[1].is_list() && a[1].len() == 0 {
        return Ok(Out::Done(a[0].clone()));
    }
    let r = each(cx, a, "StringReplace", &|cx, s| {
        cx.spend(s.len() as u64 / 8)?;
        let (mut out, mut text, mut from) = (vec![], String::new(), 0);
        p.matches(cx, s, Overlaps::No, n, &mut |s, k, m| {
            text.push_str(&s[from..m[0].unwrap()]);
            from = m[1].unwrap();
            let v = p.value(s, k, m);
            match v.as_str() {
                Some(t) => {
                    work::spend(t.len() as u64 / 8);
                    text.push_str(t);
                }
                None => {
                    out.push(Expr::str(std::mem::take(&mut text)));
                    out.push(v);
                }
            }
        })?;
        text.push_str(&s[from..]);
        if out.is_empty() {
            return Ok(Some(Expr::str(text)));
        }
        out.push(Expr::str(text));
        out.retain(|x| x.as_str() != Some(""));
        // What a rule gives is evaluated, and joined if it is a text.
        Ok(Some(Expr::call("StringExpression", out)))
    })?;
    Ok(match r {
        Out::Done(v) if v.as_str().is_none() && p.rules.iter().flatten().any(|r| r.as_str().is_none()) => Out::Eval(v),
        r => r,
    })
}

// ---------- writing ----------
/// The text that shows `e`. Texts inside it lose their quotes unless `quoted`.
/// Is it a number with a way to write it, such as `NumberForm[x, 3]`?
fn in_digits(e: &Expr) -> bool {
    !e.is_atom() && matches!(e.head_name(), Some("NumberForm" | "ScientificForm" | "EngineeringForm" | "DecimalForm" | "PercentForm" | "PaddedForm" | "AccountingForm"))
}
pub(crate) fn written(cx: &mut Cx, e: &Expr, quoted: bool) -> Result<String, Stop> {
    let mut e = &if quoted { cx.brief(e) } else { cx.formatted(e)? };
    let forms;
    if !quoted && e.any(&mut in_digits) {
        let mut seen: Vec<Expr> = vec![];
        e.visit(&mut |t| {
            if in_digits(t) {
                seen.push(t.clone());
            }
            !in_digits(t)
        });
        let texts = seen.iter().map(|t| cx.value(&Expr::call("NumberText", vec![t.clone()]))).collect::<Result<Vec<_>, _>>()?;
        if let Some(k) = texts.iter().position(|t| t.as_str().is_none()) {
            return cx.refuse(Kind::Unsupported, format!("How {} is written as a text is not known here", seen[k].text(60).0));
        }
        forms = e.rebuild_with(&|t| seen.iter().position(|s| s == t).map(|k| texts[k].clone()), &mut |t| t);
        e = &forms;
    }
    let e = match e.head_name() {
        Some("InputForm") if e.len() == 1 => return written(cx, &e.args()[0], true),
        Some("StringForm") if !e.is_empty() && e.args()[0].as_str().is_some() => return fill(cx, e.args()[0].as_str().unwrap(), &e.args()[1..]),
        _ => e,
    };
    if let Some(s) = e.as_str().filter(|_| !quoted) {
        cx.spend(s.len() as u64 / 8)?;
        return Ok(s.to_string());
    }
    cx.spend(e.size().saturating_mul(8))?;
    let _room = cx.reserve(e.size().saturating_mul(8))?;
    let s = if quoted { e.to_string() } else { quod_expr::plain(e) };
    cx.spend(s.len() as u64)?;
    Ok(s)
}
fn riffle(cx: &mut Cx, a: &[Expr]) -> R {
    if !listed(cx, &a[0], "StringRiffle")? {
        return Ok(Out::Same);
    }
    let nested = a[0].at(0).is_some_and(|x| x.is_list());
    let mut seps: Vec<(String, String, String)> = vec![];
    for s in &a[1..] {
        let t = |k: usize| s.at(k).and_then(|x| x.as_str().map(str::to_string));
        seps.push(match (s.as_str(), s.is_list() && s.len() == 3) {
            (Some(s), _) => (String::new(), s.to_string(), String::new()),
            (_, true) => match (t(0), t(1), t(2)) {
                (Some(a), Some(b), Some(c)) => (a, b, c),
                _ => return not_text(cx, s, "StringRiffle"),
            },
            _ => return not_text(cx, s, "StringRiffle"),
        });
    }
    let plain = |s: &str| (String::new(), s.to_string(), String::new());
    if seps.is_empty() && nested {
        seps.push(plain("\n"));
    }
    if seps.len() < 1 + nested as usize {
        seps.push(plain(" "));
    }
    fn go(cx: &mut Cx, e: &Expr, seps: &[(String, String, String)]) -> Result<String, Stop> {
        let Some(((a, b, c), rest)) = seps.split_first().filter(|_| e.is_list()) else { return written(cx, e, false) };
        let mut s = a.clone();
        for k in 0..e.len() {
            cx.spend(4 + b.len() as u64 / 8)?;
            if k > 0 {
                s.push_str(b);
            }
            let x = go(cx, &e.at(k).unwrap(), rest)?;
            s.push_str(&x);
        }
        s.push_str(c);
        Ok(s)
    }
    if seps.len() > 64 {
        return cx.refuse(Kind::Unsupported, "StringRiffle works at up to 64 levels");
    }
    Ok(Out::Done(Expr::str(go(cx, &a[0], &seps)?)))
}
/// Fill the places of a template: `` for the next argument, `2` for the second, `name` from an association.
fn fill(cx: &mut Cx, t: &str, a: &[Expr]) -> Result<String, Stop> {
    cx.spend(t.len() as u64)?;
    // Between <* and *> stands a program, in which # and #name are what was given
    if let Some((before, rest)) = t.split_once("<*") {
        let Some((inside, after)) = rest.split_once("*>") else { return cx.refuse(Kind::Input, "A program in the template begins with <* and does not end with *>") };
        if before.matches('`').count() % 2 != 0 {
            return cx.refuse(Kind::Input, "A place in the template begins with ` and does not end");
        }
        let e = quod_expr::parse(inside).or_else(|e| cx.refuse(Kind::Input, format!("The program {inside} in the template cannot be read: {}", e.msg)))?;
        // `` counts on over the whole template
        let used = before.matches("``").count();
        let first = fill(cx, before, a)?;
        let v = cx.value(&Expr::apply(Expr::fn1(sym::FUNCTION, e), a.to_vec()))?;
        let middle = written(cx, &v, false)?;
        let mut last = String::new();
        let mut n = used;
        for (k, piece) in after.split("``").enumerate() {
            if k > 0 {
                n += 1;
                last.push_str(&format!("`{n}`"));
            }
            last.push_str(piece);
        }
        return Ok(first + &middle + &fill(cx, &last, a)?);
    }
    let (mut out, mut next) = (String::new(), 0);
    let mut parts = t.split('`');
    out.push_str(parts.next().unwrap_or(""));
    while let Some(name) = parts.next() {
        let Some(after) = parts.next() else { return cx.refuse(Kind::Input, "A place in the template begins with ` and does not end") };
        let x = if name.is_empty() {
            next += 1;
            a.get(next - 1).cloned()
        } else if let Ok(k) = name.parse::<usize>() {
            next = next.max(k);
            k.checked_sub(1).and_then(|k| a.get(k).cloned())
        } else {
            let k = Expr::str(name);
            a.iter().find_map(|x| x.as_assoc()?.get(&k).cloned())
        };
        match x {
            Some(x) => out.push_str(&written(cx, &x, false)?),
            None if name.is_empty() => return cx.refuse(Kind::Input, format!("The template has a place number {next}, and nothing was given for it")),
            None => return cx.refuse(Kind::Input, format!("Nothing was given for the place {name} of the template")),
        }
        out.push_str(after);
    }
    Ok(out)
}
