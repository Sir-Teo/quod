//! Texts and bytes that become values, and values that become texts and bytes: tables that somebody pastes, CSV, JSON, XML,
//! workbooks, archives, pictures, sound, base64. Nothing here opens a file; that is the business of `area-files`.
//!
//! Typical questions: a table pasted from a spreadsheet | csv to json with the text below | base64 encode hello
//! Truth: Python `csv`, `json`, `xml.etree`, `base64`, `zlib`, `zipfile`, `wave`, `statistics`; files damaged by machine
//! Traps: data that never ends when it is unpacked; 1,234 and 1.234; 3/4/2024; 007; dates of spreadsheets; NA is Namibia too
//! Later: formulas of workbooks, `.mat`, statistics formats, Parquet, PDF, JPEG
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Machine}, Entry};
use quod_expr::Expr;
mod bytes;
mod convert;
mod csv;
mod guess;
mod hash;
mod json;
mod picture;
mod sheet;
mod sound;
mod xlsx;
mod xml;
mod zip;

const CSV: &str = "RFC 4180; Python 3 documentation, csv";
const JSON: &str = "RFC 8259; Python 3 documentation, json";
const BASE: &str = "RFC 4648, section 10";
const HASH: &str = "FIPS 180-4; RFC 1321; Python 3 documentation, hashlib and zlib";

/// Any text, with or without quotes.
fn plain(t: &str) -> Option<Expr> {
    let t = t.trim();
    let inner = [("\"", "\""), ("“", "”"), ("'", "'")].iter().find_map(|(a, b)| t.strip_prefix(a)?.strip_suffix(b)).unwrap_or(t);
    (!inner.is_empty()).then(|| Expr::str(inner))
}
fn is_format(e: &Expr) -> bool {
    let name = |e: &Expr| e.as_str().is_some();
    name(e) || e.is_sym("Automatic") || e.is_list() && e.len() == 2 && e.args().iter().all(name)
}
fn maybe(e: &Expr) -> bool {
    e.is_sym("True") || e.is_sym("False") || e.is_sym("Automatic")
}
pub const AREA: Area = Area::new("formats", "Tables, files and codes as text", &[
    Entry::kind("AnyText", "any text", |e| e.as_str().is_some()).read(plain).samples(&[("hello", "\"hello\""), ("\"a b\"", "\"a b\"")]),
    Entry::kind("PastedText", "the text of a table, with all its lines", |e| e.as_str().is_some()).read(|t| plain(t).filter(|_| t.contains(['\n', '"', ',']) && !["convert ", "turn ", "make ", "put "].iter().any(|w| t.trim_start().starts_with(w)))).said(sheet::text_said).samples(&[("\"a,b\"", "\"a,b\""), ("\"day,rain\n1,3\n2,5\"", "\"day,rain\n1,3\n2,5\"")]),
    Entry::kind("TableText", "the text of a table", |e| e.as_str().is_some()).read(|t| plain(t).filter(|_| t.contains(['\n', '"', ',']))).said(|e| match sheet::lines(e) { 0 | 1 => sheet::text_said(e), n => format!("of {n} lines") }).samples(&[("\"a,b\"", "\"a,b\"")]),
    Entry::kind("FormatName", "the name of a format such as CSV, or Automatic", is_format).read(|t| convert::format_named(t).map(Expr::str)).samples(&[("CSV", "\"CSV\""), ("json", "\"JSON\"")]),
    Entry::kind("YesNoAutomatic", "True, False or Automatic", maybe).samples(&[("Automatic", "Automatic"), ("True", "True")]),
    Entry::kind("BytesOrText", "a ByteArray, a text or a list of numbers from 0 to 255", |e| e.as_str().is_some() || e.head_name() == Some("ByteArray") || e.is_list()).read(|t| plain(t).filter(|_| !["decode", "encode"].iter().any(|w| quod_area::fold(t.trim()).starts_with(w)) && !["of", "for"].contains(&t.trim()))).samples(&[("hello", "\"hello\""), ("hi", "\"hi\"")]),
    Entry::kind("AnyValue", "any value", |_| true).samples(&[("5", "5"), ("{1, x}", "{1, x}")]),
    Entry::kind("BaseName", "Base64, Base64URL, Base32 or Base16", |e| e.as_str().is_some()).read(bytes::base_named).said(|e| e.as_str().unwrap_or("").to_lowercase()).samples(&[("base64", "\"Base64\""), ("hex", "\"Base16\"")]),
    Entry::kind("SignCode", "a code of signs such as UTF-8", |e| e.as_str().is_some()).samples(&[("UTF-8", "\"UTF-8\""), ("UTF-16LE", "\"UTF-16LE\"")]),
    // ---------- a table that is pasted ----------
    Entry::run("SemanticImportString[text: PastedText, Header -> YesNoAutomatic = Automatic, Decimal -> Any = Automatic, DayFirst -> YesNoAutomatic = Automatic] -> Tabular", "a table from a text: CSV, cells of a spreadsheet, Markdown or JSON, with the kind of each column", Machine, sheet::semantic)
        .pasted(sheet::pasted).ask(&["(a|) table from {text}", "(convert|turn|make|put) {text} (to|into|in) [a] table"]).cite(CSV)
        .cards(&[("How the columns were read", "ColumnTypes[#]"), ("Statistics", "TabularSummary[#]"), ("Texts in it", "TextSummary[#]"), ("Chart", "TabularChart[#]")])
        .examples(&[
            ("SemanticImportString[\"day,rain (mm)\\n1,3.5\\n2,\\n3,0.5\\n\"]", "Tabular[{\"day\" -> {1, 2, 3}, \"rain\" -> {Quantity[3.5, \"mm\"], Missing[], Quantity[0.5, \"mm\"]}}]"),
            ("SemanticImportString[\"name\\tprice\\nTee \\\"rot\\\"\\t3,50\\nMilch\\t1.200,00\"]", "Tabular[{\"name\" -> {\"Tee \\\"rot\\\"\", \"Milch\"}, \"price\" -> {3.5, 1200.}}]"),
            ("SemanticImportString[\"id,when\\n007,2024-02-29\\n012,2024-03-01\"]", "Tabular[{\"id\" -> {\"007\", \"012\"}, \"when\" -> {DateObject[{2024, 2, 29}], DateObject[{2024, 3, 1}]}}]"),
            ("SemanticImportString[\"when,n\\n3/4/2024,1\\n25/4/2024,2\"]", "Tabular[{\"when\" -> {DateObject[{2024, 4, 3}], DateObject[{2024, 4, 25}]}, \"n\" -> {1, 2}}]"),
            ("SemanticImportString[\"when,n\\n3/4/2024,1\\n5/4/2024,2\"]", "Tabular[{\"when\" -> {\"3/4/2024\", \"5/4/2024\"}, \"n\" -> {1, 2}}]"),
            ("SemanticImportString[\"when,n\\n3/4/2024,1\\n5/4/2024,2\", DayFirst -> False]", "Tabular[{\"when\" -> {DateObject[{2024, 3, 4}], DateObject[{2024, 5, 4}]}, \"n\" -> {1, 2}}]"),
            ("SemanticImportString[\"kg\\tn\\n1,234\\t1\\n5,678\\t2\", Decimal -> \",\"]", "Tabular[{\"kg\" -> {1.234, 5.678}, \"n\" -> {1, 2}}]"),
            ("SemanticImportString[\"kg\\tn\\n1,234\\t1\\n5,678\\t2\"]", "Tabular[{\"kg\" -> {1234, 5678}, \"n\" -> {1, 2}}]"),
            ("SemanticImportString[\"1,2\\n3,4\"]", "Tabular[{\"column 1\" -> {1, 3}, \"column 2\" -> {2, 4}}]"),
            ("SemanticImportString[\"a,b\\n1,2\", Header -> False]", "Tabular[{\"column 1\" -> {\"a\", \"1\"}, \"column 2\" -> {\"b\", \"2\"}}]"),
            ("SemanticImportString[\"[{\\\"a\\\": 1, \\\"b\\\": \\\"x\\\"}, {\\\"b\\\": \\\"y\\\"}]\"]", "Tabular[{\"a\" -> {1, Missing[]}, \"b\" -> {\"x\", \"y\"}}]"),
            ("SemanticImportString[\"| a | b |\\n|---|---|\\n| 1 | x |\\n| 2 | y |\"]", "Tabular[{\"a\" -> {1, 2}, \"b\" -> {\"x\", \"y\"}}]"),
            ("SemanticImportString[\"a,b\\n-2E10,1\\n-3e2,2\"]", "Tabular[{\"a\" -> {-2.*^10, -300.}, \"b\" -> {1, 2}}]"),
            ("SemanticImportString[\"a,b\\n1,2\\n3,4,5\"]", "refused The rows are not equally long"), ("SemanticImportString[\"hello\"]", "refused no table"), ("SemanticImportString[\"[{\\\"a\\\": 1,}]\"]", "refused In line 1 at place 10"),
        ]),
    // ---------- formats ----------
    Entry::run("ImportString[text: AnyText, format: FormatName = Automatic] -> Any", "the value that a text in a format stands for: rows for CSV and TSV, rules for JSON, elements for XML", Machine, convert::import_string).ask(&["value of the {format} text {text}"]).cite(JSON)
        .examples(&[
            ("ImportString[\"a,\\\"b,\\\"\\\"c\\\"\\\"\\\"\\n1,2.5\\n\", \"CSV\"]", "{{\"a\", \"b,\\\"c\\\"\"}, {1, 2.5}}"), ("ImportString[\"1\\t2\\n3\\t4\", \"TSV\"]", "{{1, 2}, {3, 4}}"), ("ImportString[\"1 2\\n3   4\", \"Table\"]", "{{1, 2}, {3, 4}}"),
            ("ImportString[\"{\\\"a\\\": [1, 2.5, null, true], \\\"b\\\": {}}\", \"JSON\"]", "{\"a\" -> {1, 2.5, Null, True}, \"b\" -> {}}"), ("ImportString[\"{\\\"a\\\": 1}\", \"RawJSON\"]", "<|\"a\" -> 1|>"), ("ImportString[\"\\\"\\\\ud83d\\\\ude00\\\"\", \"JSON\"]", "\"😀\""),
            ("ImportString[\"{\\\"a\\\": 1}\\n[2]\\n\", \"JSONLines\"]", "{{\"a\" -> 1}, {2}}"), ("ImportString[\"[1, 2\", \"JSON\"]", "refused before a bracket is closed"), ("ImportString[\"[01]\", \"JSON\"]", "refused a number is written wrongly"),
            ("ImportString[\"<a x='1'>hi<b/></a>\", \"XML\"]", "XMLObject[\"Document\"][{}, XMLElement[\"a\", {\"x\" -> \"1\"}, {\"hi\", XMLElement[\"b\", {}, {}]}], {}]"), ("ImportString[\"<!DOCTYPE a [<!ENTITY b 'c'>]><a>&b;</a>\", \"XML\"]", "refused definitions of its own"),
            ("ImportString[\"one\\ntwo\", \"Lines\"]", "{\"one\", \"two\"}"), ("ImportString[\"aGVsbG8=\", \"Base64\"]", "\"hello\""), ("ImportString[\"a,b\\n1,2\", {\"CSV\", \"Tabular\"}]", "Tabular[{\"a\" -> {1}, \"b\" -> {2}}]"), ("ImportString[\"x\", \"Sketch\"]", "refused not known here"),
        ]),
    Entry::kind("SeparatorRule", "\"FieldSeparators\" -> \";\": the sign between the values of a row", convert::is_separator).samples(&[("\"FieldSeparators\" -> \";\"", "\"FieldSeparators\" -> \";\"")]),
    Entry::run("ImportString[text: AnyText, format: FormatName, rule: SeparatorRule] -> Any", "the rows of a text whose values stand between another sign than a comma", Machine, convert::import_separated).cite(CSV)
        .examples(&[("ImportString[\"p;q\\n3,5;\\\"4;5\\\"\", \"CSV\", \"FieldSeparators\" -> \";\"]", "{{\"p\", \"q\"}, {\"3,5\", \"4;5\"}}"), ("ImportString[\"1|2\\n3|\", \"CSV\", \"FieldSeparators\" -> \"|\"]", "{{1, 2}, {3, \"\"}}"), ("ImportString[\"{}\", \"JSON\", \"FieldSeparators\" -> \";\"]", "refused rows of values")]),
    Entry::run("ExportString[value: Any, format: FormatName] -> Text", "a value as the text of a file: CSV, TSV, JSON, XML, Markdown, HTML, LaTeX, MathML, SVG", Machine, convert::export_string).cite(CSV)
        .examples(&[
            ("ExportString[{{\"a\", \"b,c\"}, {1, 2.5}}, \"CSV\"]", "\"a,\\\"b,c\\\"\\n1,2.5\\n\""), ("ExportString[Tabular[{\"m\" -> {Quantity[3, \"kg\"], Missing[]}, \"b\" -> {\"x\", \"y\"}}], \"TSV\"]", "\"m (kg)\\tb\\n3\\tx\\n\\ty\\n\""),
            ("ExportString[{\"a\" -> {1, 2.5, Null}, \"b\" -> \"é\\n\"}, \"JSON\"]", "\"{\\n  \\\"a\\\": [\\n    1,\\n    2.5,\\n    null\\n  ],\\n  \\\"b\\\": \\\"é\\\\n\\\"\\n}\""), ("ExportString[{{\"a\" -> 1}, {2}}, \"JSONLines\"]", "\"{\\\"a\\\":1}\\n[2]\\n\""), ("ExportString[{x}, \"JSON\"]", "refused no way to write x"),
            ("ExportString[XMLElement[\"a\", {\"x\" -> \"<\"}, {\"b & c\"}], \"XML\"]", "\"<?xml version=\\\"1.0\\\" encoding=\\\"UTF-8\\\"?>\\n<a x=\\\"&lt;\\\">b &amp; c</a>\""), ("ExportString[{{\"a\", 1}}, \"HTML\"]", "\"<table>\\n<tr><td>a</td><td>1</td></tr>\\n</table>\\n\""),
            ("ExportString[Tabular[{\"a\" -> {\"5 %\"}, \"b\" -> {1}}], \"LaTeX\"]", "\"\\\\begin{tabular}{lr}\\na & b \\\\\\\\\\n\\\\hline\\n5 \\\\% & 1 \\\\\\\\\\n\\\\end{tabular}\\n\""), ("ExportString[{{1, \"ab\"}, {22, \"c\"}}, \"Table\"]", "\" 1  ab\\n22  c\\n\""),
            ("StringLength[ExportString[Drawing[{{\"disc\", {0, 0}, 1, \"ink\"}}, {\"range\" -> {{-1, 1}, {-1, 1}}, \"say\" -> \"a disc\"}, {}], \"SVG\"]] > 300", "True"), ("ExportString[x^2, \"MathML\"]", "\"<math xmlns=\\\"http://www.w3.org/1998/Math/MathML\\\" display=\\\"block\\\"><msup><mrow><mi>x</mi></mrow><mrow><mn>2</mn></mrow></msup></math>\""), ("ExportString[x^2/3, \"TeX\"]", "\"\\\\frac{{x}^{2}}{3}\""), ("ExportString[{{1}}, \"XLSX\"]", "refused made of bytes"), ("ExportString[5, \"CSV\"]", "refused needs a table"),
        ]).laws(&["ImportString[ExportString[{value}, \"Text\"], \"Text\"] === ExportString[{value}, \"Text\"]"]),
    Entry::run("JSONValid[text: AnyText] -> Truth", "whether a text is JSON; a remark names the place where it is not", Exact, json::valid).cite(JSON)
        .ask(&["is {text} (valid json|correct json|well-formed json|json or not|json)", "is {text} (a|) valid json (text|string|document|)", "(validate|check) (the|this|) json {text}", "(json validator|json check|json valid) {text}"])
        .examples(&[("is {\"a\": 1} valid json", "True"), ("is {\"a\": 1,} valid json", "False"), ("JSONValid[\"{'a': 1}\"]", "False"), ("JSONValid[\"[1, 2\"]", "False"), ("JSONValid[\"\\\"x\\\"\"]", "True")]),
    Entry::run("JSONPretty[text: AnyText] -> Text", "JSON with a line for each value", Exact, json::pretty).cite(JSON)
        .ask(&["(format|pretty print|prettify|beautify|indent|tidy) (the|this|) json {text}", "(json formatter|json pretty print|pretty json|json beautifier|format json) {text}", "(pretty print|prettify|beautify) {text} as json"])
        .examples(&[("format json {\"b\":2.50,\"a\":null}", "\"{\\n  \\\"b\\\": 2.5,\\n  \\\"a\\\": null\\n}\""), ("JSONPretty[\"{\\\"a\\\":1,}\"]", "refused a name in quotes is expected"), ("JSONPretty[\"[]\"]", "\"[]\"")]),
    Entry::run("ImportByteArray[bytes: BytesOrText, format: FormatName = Automatic] -> Any", "the value that the bytes of a file stand for: a workbook, an archive, a picture, a sound or a text", Machine, convert::import_bytes).revision(2).cite("ECMA-376; RFC 2083; Python 3 documentation, wave and zipfile")
        .examples(&[
            ("ImportByteArray[ByteArray[\"YSxiCjEsMgo=\"], \"CSV\"]", "{{\"a\", \"b\"}, {1, 2}}"), ("ImportByteArray[ExportByteArray[{{\"a\", \"007\"}, {1, DateObject[{2024, 2, 29}]}, {2.5, True}}, \"XLSX\"], \"XLSX\"]", "{{{\"a\", \"007\"}, {1, DateObject[{2024, 2, 29}]}, {2.5, True}}}"),
            ("ImportByteArray[ExportByteArray[{{0, 128}, {255, 7}}, \"PNG\"]]", "Image[NumericArray[{0, 128, 255, 7}, \"U8\", {2, 2}]]"), ("ImportByteArray[ExportByteArray[{{0, 128}, {255, 7}}, \"PNG\"], {\"PNG\", \"Data\"}]", "NumericArray[{0, 128, 255, 7}, \"U8\", {2, 2}]"), ("ImportByteArray[ExportByteArray[{\"SampleRate\" -> 8000, \"Data\" -> {{0., 0.5, -1.}}}, \"WAV\"], {\"WAV\", \"Data\"}]", "{{0., 0.5, -1.}}"),
            ("ImportByteArray[ExportByteArray[{\"a.txt\" -> \"hello\"}, \"ZIP\"], {\"ZIP\", \"a.txt\"}]", "ByteArray[\"aGVsbG8=\"]"), ("ImportByteArray[ByteArray[\"H4sIAAAAAAAC/8tIzcnJVyjPL8pJAQCFEUoNCwAAAA==\"]]", "\"hello world\""), ("ImportByteArray[ByteArray[\"H4sIAAAAAAAC/8tIzcnJVyjPL8pJAQCFEUoOCwAAAA==\"]]", "refused sum of check"), ("ImportByteArray[ByteArray[\"JVBERi0xLjQK\"]]", "refused This is PDF"),
        ]),
    Entry::run("ExportByteArray[value: Any, format: FormatName] -> ByteArray", "a value as the bytes of a file, such as XLSX or PNG", Machine, convert::export_bytes).cite("ECMA-376; RFC 2083; Python 3 documentation, wave and zipfile")
        .examples(&[("ExportByteArray[{{1, 2}}, \"CSV\"]", "ByteArray[\"MSwyCg==\"]"), ("ExportByteArray[{{0, 1}}, \"BMP\"]", "ByteArray[\"Qk0+AAAAAAAAADYAAAAoAAAAAgAAAAEAAAABABgAAAAAAAgAAAATCwAAEwsAAAAAAAAAAAAAAAAA////AAA=\"]"), ("ExportByteArray[{{1, 2}, {3}}, \"PNG\"]", "refused equal rows"), ("ExportByteArray[{{1, 300}}, \"PNG\"]", "refused A picture is made of")]),
    Entry::run("ByteFormat[bytes: BytesOrText] -> Text", "what kind of file these bytes are, told from the bytes themselves", Exact, convert::format_of).cite("the first bytes that the descriptions of the formats prescribe")
        .examples(&[("ByteFormat[ByteArray[\"iVBORw0KGgo=\"]]", "\"PNG\""), ("ByteFormat[ByteArray[\"JVBERi0xLjQK\"]]", "\"PDF\""), ("ByteFormat[\"a,b\\n1,2\"]", "\"CSV\""), ("ByteFormat[ByteArray[\"UklGRhAAAABXRUJQVlA4IA==\"]]", "\"WebP\""), ("ByteFormat[ByteArray[\"SUkqAAgAAAA=\"]]", "\"TIFF\""), ("ByteFormat[ByteArray[\"/wD/\"]]", "refused do not say")]),
    Entry::run("ConvertPasted[from: FormatName, to: FormatName] -> Text", "how to turn one format into another: the text has to stand below the question", Exact, convert::nothing_pasted).ask(&["(convert|change|turn|) {from} (to|into) {to}", "how (to|do i|can i) (convert|change|turn) {from} (to|into) {to}"]).cite("no value")
        .examples(&[("csv to json", "\"Paste the CSV below these words, in the same box, and it becomes JSON\""), ("excel to csv", "\"Copy the cells in the spreadsheet and paste them below these words, in the same box, and they become CSV\"")]),
    Entry::run("$ImportFormats -> List", "the formats that can be read", Exact, |cx, _| convert::names(cx, false)).ask(&["(which|what) (files|formats|file formats|file types) can (you|quod|this|it) (read|open|import)", "(supported|known) (file formats|file types|formats)", "(which|what) (file formats|file types|formats) are (supported|known|possible|understood)"]).cite("the list in the program")
        .examples(&[("which formats can you read", "{\"CSV\", \"TSV\", \"Table\", \"JSON\", \"RawJSON\", \"JSONLines\", \"XML\", \"Text\", \"Lines\", \"Base64\", \"XLSX\", \"ZIP\", \"GZIP\", \"PNG\", \"BMP\", \"WAV\"}")]),
    Entry::run("$ExportFormats -> List", "the formats that can be written", Exact, |cx, _| convert::names(cx, true)).ask(&["(which|what) (files|formats|file formats|file types) can (you|quod|this|it) (write|save|export)"]).cite("the list in the program").examples(&[("Length[$ExportFormats]", "21"), ("First[$ExportFormats]", "\"CSV\"")]),
    // ---------- bytes and codes ----------
    Entry::value("ByteArray", "bytes, written in base64").formed(bytes::is_bytes).short(bytes::short).samples(&[("ByteArray[\"aGVsbG8=\"]", "ByteArray[\"aGVsbG8=\"]")]),
    Entry::run("ByteArray[bytes: BytesOrText] -> ByteArray", "bytes from a list of numbers from 0 to 255, or from base64", Exact, bytes::array).cite(BASE)
        .examples(&[("ByteArray[{104, 101, 108, 108, 111}]", "ByteArray[\"aGVsbG8=\"]"), ("ByteArray[{1, 300}]", "refused from 0 to 255"), ("ByteArray[\"a*b\"]", "refused the sign *")]),
    Entry::run("Normal[bytes: ByteArray] -> List", "the numbers of some bytes", Exact, bytes::normal).cite(BASE).laws(&["ByteArray[Normal[bytes]] === bytes"]).examples(&[("Normal[ByteArray[\"aGVsbG8=\"]]", "{104, 101, 108, 108, 111}")]),
    Entry::run("Length[bytes: ByteArray] -> Integer", "the number of bytes", Exact, bytes::length).laws(&["Length[bytes] == Length[Normal[bytes]]"]).examples(&[("Length[ByteArray[\"aGVsbG8=\"]]", "5")]),
    Entry::run("StringToByteArray[text: Text, encoding: SignCode = \"UTF-8\"] -> ByteArray", "the bytes of a text", Exact, bytes::from_text).cite("The Unicode Standard, section 3.9").laws(&["ByteArrayToString[StringToByteArray[text]] === text"])
        .examples(&[("StringToByteArray[\"é€\"]", "ByteArray[\"w6nigqw=\"]"), ("StringToByteArray[\"é\", \"ISO8859-1\"]", "ByteArray[\"6Q==\"]"), ("StringToByteArray[\"a😀\", \"UTF-16LE\"]", "ByteArray[\"YQA92ADe\"]"), ("StringToByteArray[\"€\", \"ASCII\"]", "refused signs that ASCII does not have")]),
    Entry::run("ByteArrayToString[bytes: ByteArray, encoding: SignCode = \"UTF-8\"] -> Text", "the text that some bytes stand for", Exact, bytes::to_text).cite("The Unicode Standard, section 3.9")
        .examples(&[("ByteArrayToString[ByteArray[\"w6nigqw=\"]]", "\"é€\""), ("ByteArrayToString[ByteArray[\"6Q==\"], \"ISO8859-1\"]", "\"é\""), ("ByteArrayToString[ByteArray[\"6Q==\"]]", "refused no text in UTF-8")]),
    Entry::run("BaseEncode[bytes: BytesOrText, code: BaseName = \"Base64\"] -> Text", "bytes or a text in base64, base32 or base16", Exact, bytes::base_encode).cite(BASE).laws(&["ByteArrayToString[BaseDecode[BaseEncode[bytes, code], code]] === bytes"])
        .ask(&["{code} encode {bytes}", "encode {bytes} (in|to|into|as|with) {code}", "(encode|convert|put|turn|translate|write|change) {bytes} (in|to|into|as) (base64|base 64)", "{bytes} (in|to|into|as) (base64|base 64)", "(base64|base 64) (of|for|encoding of|code of|code for) {bytes}", "(base64|base 64) {bytes}"])
        .examples(&[("base64 encode foobar", "\"Zm9vYmFy\""), ("BaseEncode[\"fooba\"]", "\"Zm9vYmE=\""), ("hello world in base64", "\"aGVsbG8gd29ybGQ=\""), ("base32 encode foob", "\"MZXW6YQ=\""), ("BaseEncode[\"foobar\", \"Base16\"]", "\"666f6f626172\""), ("BaseEncode[\"a\", \"Base7\"]", "refused not known here")]),
    Entry::run("BaseDecode[text: Text, code: BaseName = \"Base64\"] -> ByteArray", "the bytes behind a text in base64, base32 or base16", Exact, bytes::base_decode).cite(BASE)
        .examples(&[("BaseDecode[\"Zm9vYg==\"]", "ByteArray[\"Zm9vYg==\"]"), ("BaseDecode[\"MZXW6===\", \"Base32\"]", "ByteArray[\"Zm9v\"]"), ("BaseDecode[\"666F\", \"Base16\"]", "ByteArray[\"Zm8=\"]"), ("BaseDecode[\"Zm9vYh==\"]", "refused not complete")]),
    Entry::run("DecodedText[text: AnyText, code: BaseName = \"Base64\"] -> Any", "the text behind base64", Exact, bytes::decoded).cite(BASE).ask(&["{code} decode {text}", "decode {code} {text}", "decode {text} from (base64|base 64)", "{text} from (base64|base 64)", "what does {text} mean in (base64|base 64)", "decode [the] (base64|base 64) (text|string|code) {text}", "{text} (base64|base 64) to text", "(base64|base 64) {text} to text"])
        .examples(&[("base64 decode Zm9vYmFy", "\"foobar\""), ("decode base64 Zm9vYmE=", "\"fooba\""), ("DecodedText[\"/w==\"]", "ByteArray[\"/w==\"]"), ("base64 decode he*lo", "refused does not occur")]),
    Entry::run("URLEncode[text: AnyText] -> Text", "a text as it may stand in a web address", Exact, bytes::url_encode).cite("RFC 3986, section 2; Python 3 documentation, urllib.parse.quote").laws(&["URLDecode[URLEncode[text]] === text"])
        .ask(&["(url|uri|percent) encode {text}", "(url|uri|percent) (encoding|code) of {text}", "{text} url encoded"]).examples(&[("url encode a b&c=é", "\"a%20b%26c%3D%C3%A9\""), ("URLEncode[\"~a.b_c-d/\"]", "\"~a.b_c-d%2F\"")]),
    Entry::run("URLDecode[text: AnyText] -> Text", "the text behind the % signs of a web address", Exact, bytes::url_decode).cite("RFC 3986, section 2; Python 3 documentation, urllib.parse.unquote")
        .ask(&["(url|uri|percent) decode {text}", "decode [the] url {text}"]).examples(&[("url decode a%20b%26c", "\"a b&c\""), ("URLDecode[\"100%\"]", "refused two hexadecimal digits"), ("URLDecode[\"%ff\"]", "refused no UTF-8")]),
    Entry::run("Compress[value: AnyValue] -> Text", "a value as a short text that Uncompress reads again", Exact, bytes::compress).cite("RFC 1950 and 1951").laws(&["Uncompress[Compress[value]] === value"]).examples(&[("StringTake[Compress[{1, 2, x}], 4]", "\"1:eJ\""), ("StringLength[Compress[Table[k, {k, 100}]]] < 300", "True")]),
    Entry::run("Uncompress[text: Text] -> Any", "the value behind a text that Compress has made", Exact, bytes::uncompress).cite("RFC 1950 and 1951, written by Python's zlib and base64")
        .examples(&[("Uncompress[\"1:eJyrNtRRMNJRqIgz0jeuBQAWnANe\"]", "{1, 2, x^2/3}"), ("Uncompress[\"1:eJyrNtRRMNJRqIgz0jeuBQAWnANf\"]", "refused damaged"), ("Uncompress[\"hello\"]", "refused begins with 1:")]),
    Entry::means("BinarySerialize[value: AnyValue] -> ByteArray", "a value as bytes that BinaryDeserialize reads again; the form is that of Compress, which other programs do not read", "StringToByteArray[Compress[value]]").cite("RFC 1950 and 1951").laws(&["BinaryDeserialize[BinarySerialize[value]] === value"])
        .examples(&[("BinaryDeserialize[BinarySerialize[{1, x^2/3, \"y\"}]]", "{1, x^2/3, \"y\"}"), ("Length[BinarySerialize[Table[k, {k, 100}]]] < 300", "True")]),
    Entry::means("BinaryDeserialize[bytes: ByteArray] -> Any", "the value behind bytes that BinarySerialize has made", "Uncompress[ByteArrayToString[bytes]]").cite("RFC 1950 and 1951")
        .examples(&[("BinaryDeserialize[StringToByteArray[\"1:eJyrNtRRMNJRqIgz0jeuBQAWnANe\"]]", "{1, 2, x^2/3}"), ("BinaryDeserialize[StringToByteArray[\"hello\"]]", "refused begins with 1:")]),
    // ---------- codes that tell whether something was changed ----------
    Entry::kind("HashMethod", "MD5, SHA, SHA256, SHA384, SHA512, SHA3-256 and its relatives, CRC32 or Adler32", |e| e.as_str().is_some()).read(|t| hash::named(t).map(Expr::str)).samples(&[("sha256", "\"SHA256\""), ("sha-512", "\"SHA512\"")]),
    Entry::run("Hash[data: BytesOrText, method: HashMethod, form: Text = \"Integer\"] -> Any", "a short code of bytes or of a text in UTF-8, which changes when they do: a whole number, or HexString, DecimalString, Base64Encoding or ByteArray", Exact, hash::hash).cite(HASH)
        .examples(&[
            ("Hash[\"abc\", \"MD5\", \"HexString\"]", "\"900150983cd24fb0d6963f7d28e17f72\""), ("Hash[\"\", \"MD5\", \"HexString\"]", "\"d41d8cd98f00b204e9800998ecf8427e\""), ("Hash[\"abc\", \"SHA\", \"HexString\"]", "\"a9993e364706816aba3e25717850c26c9cd0d89d\""),
            ("Hash[\"abc\", \"SHA256\", \"HexString\"]", "\"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\""), ("Hash[\"abc\", \"SHA384\", \"HexString\"]", "\"cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7\""),
            ("Hash[\"abc\", \"SHA512\", \"HexString\"]", "\"ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f\""), ("Hash[\"123456789\", \"CRC32\"]", "3421780262"),
            ("Hash[ByteArray[\"YWJj\"], \"MD5\", \"Base64Encoding\"]", "\"kAFQmDzST7DWlj99KOF/cg==\""), ("Hash[StringRepeat[\"abcdefgh\", 14], \"SHA512\", \"HexString\"]", "\"9a832eb754d7b1a6d62b9a26d397f26275c851cd1afbafa6a030c6ad09b96ef5e55111fc49e78816a621196cfe14e2ff7a05d2eb75b1840de7cba49fa9d121c1\""), ("Hash[StringRepeat[\"abcdefgh\", 7], \"MD5\", \"HexString\"]", "\"6fb1bdc4b59e006fc6165dedceeecd0e\""), ("Hash[StringRepeat[\"abcdefgh\", 15], \"SHA\", \"HexString\"]", "\"035adf3c6a639c769beb1de3d21e9e7b77677f99\""),
            ("Hash[\"abc\", \"SHA3-224\", \"HexString\"]", "\"e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf\""), ("Hash[\"abc\", \"SHA3-256\", \"HexString\"]", "\"3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532\""), ("Hash[\"\", \"SHA3-384\", \"HexString\"]", "\"0c63a75b845e4f7d01107d852e4c2485c51a50aaaa94fc61995e71bbee983a2ac3713831264adb47fb6bd1e058d5f004\""), ("Hash[StringRepeat[\"abcdefgh\", 34], \"SHA3-256\", \"HexString\"]", "\"99edaa11f5c0a3cad4efdec1ac8221c2032231751108e328cdd88b45572fc131\""), ("Hash[StringRepeat[\"abcdefgh\", 9], \"SHA3-512\", \"HexString\"]", "\"1e1a302ce1c4e45c66117cc1c88bc634dc3c965da103da1c82020462fcc5868c68c713a90cb153091c2a067eb5178c308726a3d3019a12593125400d2fd6acb4\""), ("Hash[\"abc\", \"SHA3-128\"]", "refused no method"), ("Hash[\"abc\", \"MD5\", \"Roman\"]", "refused can be written as"),
        ]),
    Entry::means("TextHash[text: AnyText, method: HashMethod] -> Text", "a short code of a text with the signs 0 to 9 and a to f", "Hash[text, method, \"HexString\"]").cite(HASH)
        .ask(&["{method} (hash|checksum|digest|sum) (of|for) {text}", "(hash|checksum|digest) (of|for) {text} (in|with|using|by) {method}", "hash {text} (with|using|in|by|as) {method}", "{text} hashed (with|using|in|by|as) {method}"])
        .examples(&[("sha-1 hash of abc", "\"a9993e364706816aba3e25717850c26c9cd0d89d\""), ("hash abc with md5", "\"900150983cd24fb0d6963f7d28e17f72\"")]),
    Entry::means("MD5Text[text: AnyText] -> Text", "the MD5 code of a text", "Hash[text, \"MD5\", \"HexString\"]").cite(HASH).ask(&["(md5|md 5) (of|for|encode|) {text}"]).examples(&[("md5 of hello", "\"5d41402abc4b2a76b9719d911017c592\""), ("md5 abc", "\"900150983cd24fb0d6963f7d28e17f72\"")]),
    Entry::means("SHA1Text[text: AnyText] -> Text", "the SHA-1 code of a text", "Hash[text, \"SHA\", \"HexString\"]").cite(HASH).ask(&["(sha1|sha-1|sha 1) (of|for|) {text}"]).examples(&[("sha1 abc", "\"a9993e364706816aba3e25717850c26c9cd0d89d\"")]),
    Entry::means("SHA256Text[text: AnyText] -> Text", "the SHA-256 code of a text", "Hash[text, \"SHA256\", \"HexString\"]").cite(HASH).ask(&["(sha256|sha-256|sha 256) (of|for|) {text}"]).examples(&[("sha256 of abc", "\"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\"")]),
    Entry::means("SHA512Text[text: AnyText] -> Text", "the SHA-512 code of a text", "Hash[text, \"SHA512\", \"HexString\"]").cite(HASH).ask(&["(sha512|sha-512|sha 512) (of|for|) {text}"]).examples(&[("sha512 of abc", "\"ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f\"")]),
    Entry::means("CRC32Text[text: AnyText] -> Text", "the CRC-32 check sum of a text", "Hash[text, \"CRC32\", \"HexString\"]").cite(HASH).ask(&["(crc32|crc-32|crc 32|crc) (of|for|) {text}"]).examples(&[("crc32 of 123456789", "\"cbf43926\"")]),
    // ---------- not yet ----------
    Entry::planned("ImportMAT[bytes: BytesOrText] -> Any", "the values in a .mat file of MATLAB"),
]);
