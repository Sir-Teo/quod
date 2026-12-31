"""Texts, their patterns, and values written to and read from formats. Files on the disk cannot be asked for here."""
import base64
import hashlib
import json
import re
import urllib.parse
import zlib
from make import *

S = lambda v: '"' + v.replace('\\', '\\\\').replace('"', '\\"') + '"' if isinstance(v, str) else '{' + ', '.join(map(S, v)) + '}' if isinstance(v, (list, tuple)) else str(v)
topic('finding and changing')
for q, v in [('StringReplace["2025-11-04", RegularExpression["(\\\\d+)-(\\\\d+)-(\\\\d+)"] -> "$3.$2.$1"]', re.sub(r'(\d+)-(\d+)-(\d+)', r'\3.\2.\1', '2025-11-04')),
             ('StringCases["k7 m22 q5", RegularExpression["([a-z])(\\\\d+)"] -> {"$2", "$1"}]', [(b, a) for a, b in re.findall(r'([a-z])(\d+)', 'k7 m22 q5')]),
             ('StringCases["price 12, tax 3", DigitCharacter..]', re.findall(r'\d+', 'price 12, tax 3')),
             ('StringCases["cat cot cut", RegularExpression["c(?=u)"]]', re.findall('c(?=u)', 'cat cot cut')),
             ('StringCases["aaa", "aa", Overlaps -> True]', ['aa', 'aa']), ('StringCases["wxyz", __, Overlaps -> All] // Length', 10),
             ('StringSplit["one, two;three", {", ", ";"}]', re.split(', |;', 'one, two;three')), ('StringSplit["a7b8c", d : DigitCharacter :> "[" <> d <> "]"]', ['a', '[7]', 'b', '[8]', 'c']),
             ('StringPosition["banana", "an"]', [[2, 3], [4, 5]]), ('StringCount["Mississippi", "ss"]', 2), ('StringMatchQ["AB-1234", LetterCharacter ~~ LetterCharacter ~~ "-" ~~ DigitCharacter ..]', 'True_'),
             ('StringReplace["the cat the dog", "the" -> "a", 1]', 'a cat the dog'), ('StringTake["harvest", {2, -3}]', 'harvest'[1:-2]), ('StringDrop["harvest", -3]', 'harvest'[:-3]), ('StringReverse["stressed"]', 'stressed'[::-1]), ('StringPadLeft["42", 6, "0"]', '000042'),
             ('StringRiffle[{3, 5, 8}, " < "]', '3 < 5 < 8'), ('Capitalize["quiet river", "AllWords"]', 'Quiet River'), ('StringTemplate["`a` plus `b`"][<|"a" -> 2, "b" -> 9|>]', '2 plus 9'), ('StringTemplate["<* 3 #1 *> of `2`"][4, "ten"]', '12 of ten'), ('TextString[{1/2, "ok"}]', '{1/2, ok}'),
             ('Characters["abc"]', list('abc')), ('ToCharacterCode["Az"]', [65, 122]), ('CharacterRange["d", "h"]', list('defgh')), ('StringJoin[Riffle[{"x", "y", "z"}, "-"]]', 'x-y-z'), ('EditDistance["kitchen", "chicken"]', 4), ('HammingDistance["10110", "11100"]', 2),
             ('Alphabet["Greek"][[3]]', '\u03b3'), ('CharacterCounts["level"]["e"]', 2), ('WordCounts["a rose is a rose"]["rose"]', 2)]:
    t(q, 'value ' + ('True' if v == 'True_' else S(v)), 'python')


def distance(a, b):
    d = list(range(len(b) + 1))
    for i, p in enumerate(a, 1):
        d, last = [i], d
        for j, q in enumerate(b, 1):
            d.append(min(last[j] + 1, d[-1] + 1, last[j - 1] + (p != q)))
    return d[-1]


assert distance('kitchen', 'chicken') == 4 and sum(a != b for a, b in zip('10110', '11100')) == 2
t('SequenceAlignment["cold", "could"]', 'value {"co", {"", "u"}, "ld"}')
topic('words of a language')
says('TextSentences["We met Prof. Bell at noon. He smiled."] // Length', '2')
says('WordCounts["to be or not to be", 2][{"to", "be"}]', '2')
says('WordStem["houses"]', 'hous || house', 'law')
says('which language is "das Haus steht am Fluss"', 'german')
says('words that start with str and end with ng', 'string & strong')
says('plural of mouse', 'mice')
says('DictionaryWordQ["xqzt"]', 'False || no')
topic('writing and reading formats')
says('ImportString["{\\"a\\": [1, 2, {\\"b\\": null}]}", "JSON"]', 'a & {1, 2, & Null', 'python')
t('ImportString["x,y\\n1,\\n,5", "CSV"]', 'value {{"x", "y"}, {1, ""}, {"", 5}}', 'python')
t('ImportString["p;q\\n3,5;4", "CSV", "FieldSeparators" -> ";"]', 'says 3.5 || 7/2 || 3,5')
says('ExportString[{{1, "a, b"}, {2, "c"}}, "CSV"]', '"a, b" || \\"a, b\\"', 'python')
says('ExportString[<|"n" -> 3, "ok" -> True|>, "JSON"]', 'n & 3 & true', 'python')
says('ExportString[x^2/3, "MathML"]', 'mfrac & msup || msup', 'law')
says('TeXForm[Sqrt[x]/2]', '\\frac{\\sqrt{x}}{2}', 'law')
t('ToExpression["\\\\frac{a}{4}", TeXForm]', 'value a/4')
t('ToExpression["\\\\sqrt{9} + 1", TeXForm]', 'value 4')
says('CForm[x^3 + 1]', 'pow(x, 3) || Power(x,3) || x*x*x || pow(x,3)', 'law')
says('x^2 + sin(x) as python code', 'x**2 & sin(x)', 'law')
t('ImportString["<r><v>4</v><v>9</v></r>", "XML"] // Cases[#, XMLElement["v", _, {w_}] :> w, Infinity] &', 'value {"4", "9"}')
t('Interpreter["Integer"]["1204"]', 'value 1204')
t('Interpreter["Number"]["2,350.5"]', 'value 2350.5')
t('URLParse["https://eve@example.org:8443/x/y.html?k=2#end", "Port"]', 'value 8443', 'python'); assert urllib.parse.urlparse('https://eve@example.org:8443/x/y.html?k=2#end').port == 8443
t('URLEncode["a b&c/\u00fc"]', 'value ' + S(urllib.parse.quote('a b&c/\u00fc', safe='')), 'python')
t('URLBuild[{"https://example.org", "a", "b"}, {"q" -> "1 2"}]', 'value "https://example.org/a/b?q=1+2" || "https://example.org/a/b?q=1%202"')
t('BinaryDeserialize[BinarySerialize[{1, x, "y"}]]', 'value {1, x, "y"}', 'law')
t('Uncompress[Compress[{3, z^2}]]', 'value {3, z^2}', 'law')
t('BaseEncode[StringToByteArray["quince"]]', 'value ' + S(base64.b64encode(b'quince').decode()), 'python')
for alg, h in [('SHA256', 'sha256'), ('MD5', 'md5'), ('SHA3-256', 'sha3_256'), ('SHA512', 'sha512')]:
    says(f'Hash["quince", "{alg}", "HexString"]', hashlib.new(h, b'quince').hexdigest(), 'python')
says('Hash["quince", "CRC32"]', str(zlib.crc32(b'quince')), 'python')
t('Decrypt["k1", Encrypt["k1", "meet at six"]]', 'value "meet at six"', 'law')
json.loads('{"a": [1, 2, {"b": null}]}')
