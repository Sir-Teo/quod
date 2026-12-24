//! Names of files, and reading and writing them. An area has no way to a file but the door, which asks what whoever started
//! the program has allowed. What is in a file is read by `area-formats`.
//!
//! Typical questions: open sales.csv | which files are in this folder | extension of report.final.pdf
//! Truth: Python `os.path`, `pathlib` and `struct`; files in memory; a test that nothing works without leave
//! Traps: rules for paths differ by system; nothing that exists is written over by copying; a name that begins with a point
//! Later: streams that stay open, which need a state between calls; the present folder as a setting; the network
#![forbid(unsafe_code)]
use quod_area::{fold, Area, Basis::{Exact, Sourced}, Entry};
use quod_expr::Expr;
mod disk;
mod path;

const PATHS: &str = "Python 3 documentation, os.path";
const STRUCT: &str = "Python 3 documentation, struct";

/// `sales.csv`, `data/a b.txt` or anything in quotes: a name with an ending or with a folder in front.
fn file(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some(i) = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        return (!i.is_empty()).then(|| Expr::str(i));
    }
    let t = ["the file ", "file ", "my file ", "my "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let end = path::cut(&path::last(t, false)).1.to_string();
    let ending = (1..9).contains(&end.len()) && end.chars().all(char::is_alphanumeric) && end.contains(char::is_alphabetic);
    // A name may have spaces, but words that join a question are none of it
    let words: Vec<&str> = t.split(' ').collect();
    let one = words.len() == 1 || words.len() < 6 && !words.iter().any(|w| w.contains('/') || ["a", "the", "my", "of", "in", "from", "to", "is", "for", "with", "and", "or", "as", "file", "called", "named", "without", "into", "than", "does"].contains(&fold(w).as_str()));
    let clean = one && !t.contains(['?', '*', '=', '[', ']', '(', ')', ',', '^', ';']);
    (clean && (ending && !t.starts_with('.') || t.starts_with(['/', '~', '.']) && t.contains('/') && t.contains(char::is_alphabetic))).then(|| Expr::str(t))
}
/// `photos/summer`: anything with a / between two names.
fn path_said(t: &str) -> Option<Expr> {
    let t = t.trim();
    file(t).or_else(|| (t.contains('/') && !t.contains(' ') && t.contains(char::is_alphabetic)).then(|| Expr::str(t)))
}
fn is_text(e: &Expr) -> bool {
    e.as_str().is_some()
}
fn form(e: &Expr) -> bool {
    is_text(e) || e.is_sym("Automatic") || e.is_list() && e.len() == 2 && e.args().iter().all(is_text)
}
pub const AREA: Area = Area::new("files", "Files and folders", &[
    Entry::kind("FileName", "the name of a file", is_text).read(file).samples(&[("example.txt", "\"example.txt\""), ("data/a.csv", "\"data/a.csv\"")]),
    Entry::kind("FileForm", "the format of a file, or Automatic", form).samples(&[("CSV", "\"CSV\""), ("Automatic", "Automatic")]),
    Entry::kind("ManyOrInfinity", "a number of levels, or Infinity", |e| e.as_i64().is_some_and(|n| n >= 0) || e.is_sym("Infinity")).samples(&[("1", "1"), ("Infinity", "Infinity")]),
    Entry::kind("PathText", "the names of folders and a file with / between them", is_text).read(path_said).samples(&[("/home/ann/a.txt", "\"/home/ann/a.txt\""), ("a/b", "\"a/b\"")]),
    Entry::kind("PathNames", "a list of names, {\"photos\", \"a.jpg\"}", |e| e.is_list() && e.args().iter().all(is_text)).samples(&[("{\"a\", \"b\"}", "{\"a\", \"b\"}")]),
    Entry::kind("SystemName", "Unix, MacOSX or Windows", is_text).samples(&[("Unix", "\"Unix\""), ("Windows", "\"Windows\"")]),
    Entry::kind("NumberType", "a type of numbers in a file of bytes, such as Byte or Real64", is_text).samples(&[("Byte", "\"Byte\""), ("Integer16", "\"Integer16\"")]),
    Entry::kind("ReadKind", "String for lines, Word, Number, Character or Expression", |e| e.as_sym().is_some()).samples(&[("String", "String"), ("Word", "Word")]),
    // Chosen and worded by hand after the descriptions of the source; a media type only where IANA has it as well
    Entry::facts("FileEnding", "a kind of file|kinds of files", include_str!("endings.tsv"))
        .examples(&[("full name of heic file", "\"High Efficiency Image File Format with HEVC compression\""), ("contents of .shp file", "\"map data\""), ("mime type of json", "\"application/json\""), ("media type of png files", "\"image/png\"")]),
    Entry::means("KindOfFile[x: FileEnding] -> Text", "what the ending of a file stands for and what is in such a file", "StringJoin[FullName[x], \": \", FileContents[x]]")
        .ask(&["meaning of {x}", "(a|an|) {x} file", "{x} files", "(file extension|file format|file type|extension) {x}", "(what kind of|which kind of) file is (a|an|) {x}", "what are {x} files", "(what does|what do) (a|an|) {x} (file|files|) (contain|have in it)", "{x} file (meaning|explained)", "(what does|what do|what did) [the letters] {x} (stand for|mean|abbreviate)", "(full form|abbreviation) (of|for) {x}"]).cards(&[("Media type", "MediaType[x]")])
        .examples(&[("what is a csv file", "\"Comma Separated Values: a table as text\""), ("what does pdf stand for", "\"Portable Document Format: a document for reading and printing\""), ("file extension heic", "\"High Efficiency Image File Format with HEVC compression: a picture\"")]),
    // ---------- names ----------
    Entry::run("FileNameJoin[names: PathNames, OperatingSystem -> SystemName = \"Unix\"] -> Text", "names of folders and a file as one path", Exact, path::join).cite(PATHS)
        .examples(&[("FileNameJoin[{\"photos\", \"summer\", \"a.jpg\"}]", "\"photos/summer/a.jpg\""), ("FileNameJoin[{\"\", \"etc\", \"hosts\"}]", "\"/etc/hosts\""), ("FileNameJoin[{\"C:\", \"a\", \"b\"}, OperatingSystem -> \"Windows\"]", "\"C:\\\\a\\\\b\""), ("FileNameJoin[{\"a\", \"/b\"}]", "refused begins at the root")]),
    Entry::run("FileNameSplit[path: PathText, OperatingSystem -> SystemName = \"Unix\"] -> List", "the names that a path is made of; an empty one at the beginning is the root", Exact, path::split).cite(PATHS).laws(&["FileNameJoin[FileNameSplit[path]] === path"])
        .examples(&[("FileNameSplit[\"/home/ann/a.txt\"]", "{\"\", \"home\", \"ann\", \"a.txt\"}"), ("FileNameSplit[\"C:\\\\Users\\\\ann\", OperatingSystem -> \"Windows\"]", "{\"C:\", \"Users\", \"ann\"}")]),
    Entry::run("FileNameTake[path: PathText, n: Integer = -1, OperatingSystem -> SystemName = \"Unix\"] -> Text", "the last name of a path, or the first or last n", Exact, path::take).ask(&["(file name|filename) (of|in|from) {path}", "name of the file {path}"]).cite(PATHS)
        .examples(&[("FileNameTake[\"/home/ann/a.txt\"]", "\"a.txt\""), ("FileNameTake[\"/home/ann/a.txt\", 1]", "\"/home\""), ("FileNameTake[\"/home/ann/a.txt\", -2]", "\"ann/a.txt\""), ("file name of C:\\Users\\ann\\notes.txt", "\"notes.txt\""), ("FileNameTake[\"a\", 3]", "refused only 1")]),
    Entry::run("FileNameDrop[path: PathText, n: Integer = -1, OperatingSystem -> SystemName = \"Unix\"] -> Text", "a path without its last name, or without the first or last n", Exact, path::drop).cite(PATHS)
        .examples(&[("FileNameDrop[\"/home/ann/a.txt\"]", "\"/home/ann\""), ("FileNameDrop[\"/home/ann/a.txt\", 2]", "\"a.txt\"")]),
    Entry::run("FileBaseName[path: FileName, OperatingSystem -> SystemName = \"Unix\"] -> Text", "the name of a file without its folder and its last ending", Exact, path::base).ask(&["(name of|file name|filename) {path} without (the|) (extension|ending)", "{path} without (the|its) (extension|ending)", "(file name|filename|name) without (the|) (extension|ending) of {path}"]).cite(PATHS)
        .examples(&[("FileBaseName[\"/home/ann/a.tar.gz\"]", "\"a.tar\""), ("FileBaseName[\".profile\"]", "\".profile\"")]),
    Entry::run("FileExtension[path: FileName, OperatingSystem -> SystemName = \"Unix\"] -> Text", "the last ending of the name of a file, without the point", Exact, path::ending).ask(&["(file|filename|) (extension|ending) of {path}", "(what is|) the (file|) (extension|ending) of {path}"]).cite(PATHS)
        .examples(&[("extension of report.final.pdf", "\"pdf\""), ("FileExtension[\"/home/ann/a.tar.gz\"]", "\"gz\""), ("FileExtension[\".profile\"]", "\"\""), ("FileExtension[\"C:\\\\a.b\\\\c\", OperatingSystem -> \"Windows\"]", "\"\"")]),
    Entry::run("DirectoryName[path: FileName, n: Integer = 1, OperatingSystem -> SystemName = \"Unix\"] -> Text", "the folder that a file is in, or the one n steps up", Exact, path::folder).ask(&["folder of {path}", "(which|what) folder is {path} in"]).cite(PATHS)
        .examples(&[("DirectoryName[\"/home/ann/a.txt\"]", "\"/home/ann/\""), ("DirectoryName[\"/home/ann/a.txt\", 2]", "\"/home/\""), ("DirectoryName[\"a.txt\"]", "\"\""), ("DirectoryName[\"a.txt\", 0]", "refused 1 or more")]),
    Entry::run("FileNameDepth[path: PathText, OperatingSystem -> SystemName = \"Unix\"] -> Integer", "the number of names in a path, the root counted as one", Exact, path::depth).cite(PATHS).laws(&["FileNameDepth[path] == Length[FileNameSplit[path]]"]).examples(&[("FileNameDepth[\"/home/ann/a.txt\"]", "4"), ("FileNameDepth[\"a/b\"]", "2")]),
    Entry::means("ParentDirectory[path: PathText, n: Integer = 1] -> Text", "the folder above a folder", "FileNameDrop[path, -n]").cite(PATHS).examples(&[("ParentDirectory[\"/home/ann\"]", "\"/home\"")]),
    Entry::means("$PathnameSeparator -> Text", "what stands between the names of a path", "\"/\"").cite(PATHS).examples(&[("StringJoin[\"a\", $PathnameSeparator]", "\"a/\"")]),
    // ---------- what is there ----------
    Entry::run("FileNames[pattern: Any = \"*\", folder: Text = \"\", levels: ManyOrInfinity = 1] -> List", "the names in a folder that fit a pattern, also in the folders below", Sourced, disk::names).acts()
        .examples(&[("FileNames[\"*.csv\"]", "{\"example.csv\"}"), ("FileNames[]", "{\"example.csv\", \"example.txt\"}"), ("FileNames[\"example.@\"]", "{\"example.csv\", \"example.txt\"}"), ("FileNames[\"@m*.txt\"]", "{\"example.txt\"}"), ("FileNames[\"@example.txt\"]", "{}"), ("FileNames[\"*\", \"none\"]", "refused no folder"), ("CompoundExpression[WriteString[\"d/a.txt\", \"x\"], FileNames[\"*.txt\", \"\", 2]]", "{\"d/a.txt\", \"example.txt\"}"), ("FileNames[5]", "refused needs a pattern")]),
    Entry::means("FolderContents[] -> List", "what is in the present folder", "FileNames[]").ask(&["(which|what) files are (in this folder|in the folder|in the present folder|here|there)", "(list|show) (all|the|my|) files", "(list|show|) (all|the|my|) files (here|in here)", "(list|show) (all|the|my|) files in (this|the|the present|the current) folder", "in (this|the present|the current) folder", "(this|the present|the current) folder"]).acts()
        .examples(&[("list files", "{\"example.csv\", \"example.txt\"}")]),
    Entry::run("FileExistsQ[path: FileName] -> Truth", "whether there is a file or folder with this name", Sourced, disk::exists).ask(&["(does|do) {path} exist", "is there (a file|a file called|a file named|) {path}"]).acts()
        .examples(&[("does example.txt exist", "True"), ("FileExistsQ[\"none/a.txt\"]", "False"), ("FileExistsQ[\"../a\"]", "refused not among the files")]),
    Entry::run("DirectoryQ[path: FileName] -> Truth", "whether there is a folder with this name", Sourced, disk::is_folder).acts().examples(&[("DirectoryQ[\"example.txt\"]", "False"), ("CompoundExpression[WriteString[\"d/a.txt\", \"x\"], DirectoryQ[\"d\"]]", "True")]),
    Entry::run("FileType[path: FileName] -> Any", "File, Directory or None", Sourced, disk::kind).acts().examples(&[("FileType[\"example.txt\"]", "File"), ("FileType[\"none\"]", "None"), ("ToString[FileType[\"example.txt\"]]", "\"File\"")]),
    Entry::run("FileByteCount[path: FileName] -> Integer", "the number of bytes in a file", Sourced, disk::size).ask(&["(size in bytes|number of bytes) of {path}"]).acts()
        .examples(&[("FileByteCount[\"example.txt\"]", "8"), ("FileByteCount[\"none.txt\"]", "refused no file")]),
    Entry::means("FileSize[path: FileName] -> Quantity", "the size of a file", "Quantity[FileByteCount[path], \"B\"]").ask(&["(file size|size) of (the file|) {path}", "how (big|large) is (the file|) {path}"]).acts().examples(&[("how big is example.txt", "Quantity[8, \"B\"]")]),
    Entry::run("FileFormat[path: FileName] -> Text", "what a file is, told from what is in it and not from its name", Sourced, disk::format).ask(&["(what kind of file|what type of file|which format|what format) is {path}", "(file type|format) of {path}"]).acts()
        .examples(&[("FileFormat[\"example.csv\"]", "\"CSV\""), ("what kind of file is example.txt", "\"Text\"")]),
    Entry::run("FileHash[path: FileName, method: Text = \"MD5\", form: Text = \"Integer\"] -> Any", "a short code of what is in a file, which changes when the file does: MD5, SHA, SHA256, SHA384, SHA512, CRC32 or Adler32, as Integer or as HexString", Exact, disk::hash).cite("FIPS 180-4; RFC 1321").acts()
        .examples(&[("FileHash[\"example.txt\"]", "43307447345632446922772936799956301773"), ("FileHash[\"example.txt\", \"SHA256\", \"HexString\"]", "\"c3f9c8c283a2b1f2f1896f27a01cbe3cddc0c9d93f752e4639035a0f5b36f6e8\""), ("FileHash[\"none\", \"MD5\"]", "refused There is no")]),
    Entry::means("FileCheck[path: FileName] -> Text", "the SHA-256 code of a file, with which people compare a download", "FileHash[path, \"SHA256\", \"HexString\"]").cite("FIPS 180-4").acts().ask(&["(sha256|sha-256|checksum|hash|sha256 checksum|sha256 hash) of (the file|file) {path}", "(checksum|hash) of {path}"])
        .examples(&[("checksum of example.txt", "\"c3f9c8c283a2b1f2f1896f27a01cbe3cddc0c9d93f752e4639035a0f5b36f6e8\"")]),
    Entry::means("FileMD5[path: FileName] -> Text", "the MD5 code of a file", "FileHash[path, \"MD5\", \"HexString\"]").cite("RFC 1321").acts().ask(&["(md5|md5 checksum|md5 hash) of (the file|file) {path}"]).examples(&[("md5 of the file example.txt", "\"2094b601daac3d68f5aed51d3c20f7cd\"")]),
    // ---------- reading ----------
    Entry::run("Import[path: FileName, format: FileForm = Automatic] -> Any", "what is in a file, by its ending or in a format that is named", Sourced, disk::import).acts()
        .examples(&[("Import[\"example.csv\"]", "{{\"a\", \"b\"}, {1, 2}, {3, 4}}"), ("Import[\"example.csv\", \"Tabular\"]", "Tabular[{\"a\" -> {1, 3}, \"b\" -> {2, 4}}]"), ("Import[\"example.txt\"]", "\"one\\ntwo\\n\""), ("Import[\"example.txt\", \"Lines\"]", "{\"one\", \"two\"}"), ("Import[\"none.csv\"]", "refused There is no file none.csv"), ("Import[\"https://example.org/a.csv\"]", "refused")]),
    Entry::run("SemanticImport[path: FileName, Sheet -> Text = \"\"] -> Tabular", "the table in a file, with the kind of each column", Sourced, disk::table).acts()
        .examples(&[("SemanticImport[\"example.csv\"]", "Tabular[{\"a\" -> {1, 3}, \"b\" -> {2, 4}}]"), ("SemanticImport[\"example.csv\", Sheet -> \"x\"]", "refused no workbook"), ("SemanticImport[\"example.txt\"]", "refused no table"), ("CompoundExpression[Export[\"a.xlsx\", {{\"n\"}, {5}}], SemanticImport[\"a.xlsx\", Sheet -> \"Sheet1\"]]", "Tabular[{\"n\" -> {5}}]")]),
    Entry::run("OpenedFile[path: FileName] -> Any", "a table if the file has one, and otherwise its contents", Sourced, disk::open).ask(&["(open|load|read|import) (the file|file|) {path}", "(the|) file {path}", "in (the|) file {path}", "inside (the|) (file|) {path}", "(content|contents|table) (of|in) (the file|) {path}", "display (the|) (file|) {path}"]).acts()
        .cards(&[("How the columns were read", "ColumnTypes[#]"), ("Statistics", "TabularSummary[#]"), ("Texts in it", "TextSummary[#]"), ("Chart", "TabularChart[#]")])
        .examples(&[("open example.csv", "Tabular[{\"a\" -> {1, 3}, \"b\" -> {2, 4}}]"), ("read the file example.txt", "\"one\\ntwo\\n\"")]),
    Entry::run("OpenHelp[] -> Text", "how to get a table or a text into the program", Exact, disk::help).cite("no value").ask(&["(open|load|import|upload|read) (my|a|the|an) (file|csv|csv file|excel file|spreadsheet|excel sheet|table|document|data)", "(paste|enter|type in|insert) (my|a|the|) (table|data|spreadsheet)", "(open|load|import|upload|read|paste) (csv|csv files|excel|excel files|spreadsheets|files|data)", "can (i|you) (open|load|import|upload|read) (csv|csv files|excel|excel files|spreadsheets|files)", "how (do i|can i|to) (open|load|import|upload|read|paste) (my|a|the|an) (file|csv|csv file|excel file|spreadsheet|excel sheet|table|document|data)"])
        .examples(&[("open my file", "\"On the page press Open a file, or drop the file there: it is read on your device and sent nowhere. Cells and texts can also be copied and pasted into the box, all lines together. In the program for the terminal write the name of the file, such as: open sales.csv\""), ("how do i open a csv file", "\"On the page press Open a file, or drop the file there: it is read on your device and sent nowhere. Cells and texts can also be copied and pasted into the box, all lines together. In the program for the terminal write the name of the file, such as: open sales.csv\"")]),
    Entry::run("ReadString[path: FileName] -> Text", "the text in a file", Sourced, disk::read_text).acts().examples(&[("ReadString[\"example.txt\"]", "\"one\\ntwo\\n\"")]),
    Entry::run("ReadList[path: FileName, what: ReadKind = Expression, n: ManyOrInfinity = Infinity] -> List", "what is in a file one after the other: String for lines, Word, Number, Character or Expression", Sourced, disk::read_list).acts()
        .examples(&[("ReadList[\"example.txt\", String]", "{\"one\", \"two\"}"), ("ReadList[\"example.txt\", Word, 1]", "{\"one\"}"), ("ReadList[\"example.txt\", Number]", "refused no number"), ("CompoundExpression[WriteString[\"n\", \"1 2.5\\n3\"], ReadList[\"n\", Number]]", "{1, 2.5, 3}"), ("CompoundExpression[WriteString[\"n\", \"1+1\\nx^2\"], ReadList[\"n\"]]", "{2, x^2}")]),
    Entry::run("ReadByteArray[path: FileName] -> Any", "the bytes of a file", Sourced, disk::read_bytes).acts().examples(&[("ReadByteArray[\"example.txt\"]", "ByteArray[\"b25lCnR3bwo=\"]")]),
    Entry::run("BinaryReadList[path: FileName, type: NumberType = \"Byte\", ByteOrdering -> Integer = -1] -> List", "the numbers in a file of bytes", Sourced, disk::read_binary).cite(STRUCT).acts()
        .examples(&[("BinaryReadList[\"example.txt\"]", "{111, 110, 101, 10, 116, 119, 111, 10}"), ("BinaryReadList[\"example.txt\", \"Integer16\"]", "{28271, 2661, 30580, 2671}"), ("BinaryReadList[\"example.txt\", \"Integer32\", ByteOrdering -> 1]", "{1869505802, 1953984266}"), ("BinaryReadList[\"example.txt\", \"Word\"]", "refused not known here")]),
    Entry::run("FindList[path: FileName, text: Text] -> List", "the lines of a file that contain a text", Sourced, disk::find).ask(&["(lines|find lines|find the lines) (with|containing|that contain) {text} in {path}"]).acts().examples(&[("FindList[\"example.txt\", \"w\"]", "{\"two\"}")]),
    Entry::known("Get[path: Text] -> Any", "reads a file of the language and works it out").examples(&[("CompoundExpression[Put[1 + x^2, \"f\"], Get[\"f\"]]", "1 + x^2")]),
    Entry::known("Needs[name: Text] -> Any", "reads a package if that has not been done").examples(&[("CompoundExpression[WriteString[\"p.wl\", \"BeginPackage[\\\"p`\\\"]\\nEndPackage[]\"], Needs[\"p`\", \"p.wl\"]]", "Null")]),
    // ---------- writing ----------
    Entry::run("Export[path: FileName, value: Any, format: FileForm = Automatic, OverwriteTarget -> Truth = False] -> Text", "writes a value into a new file, in the format of its ending", Exact, disk::export).cite("no value").acts()
        .examples(&[("CompoundExpression[Export[\"new.csv\", {{\"a\", \"b\"}, {1, 2.5}}], ReadString[\"new.csv\"]]", "\"a,b\\n1,2.5\\n\""), ("Export[\"new.json\", {\"a\" -> 1}]", "\"new.json\""), ("CompoundExpression[Export[\"t\", {1, 2}, \"JSON\"], Import[\"t\", \"JSON\"]]", "{1, 2}"), ("Export[\"new\", {1}]", "refused does not say in which format"), ("Export[\"example.csv\", {{1}}]", "refused already"), ("CompoundExpression[Export[\"example.csv\", {{1}}, OverwriteTarget -> True], ReadString[\"example.csv\"]]", "\"1\\n\""), ("CompoundExpression[Export[\"a.xlsx\", {{\"n\", \"d\"}, {5, DateObject[{2024, 5, 6}]}}], Import[\"a.xlsx\"]]", "{{{\"n\", \"d\"}, {5, DateObject[{2024, 5, 6}]}}}"), ("Export[\"/etc/a.csv\", {1}]", "refused")]),
    Entry::run("Put[value: Any, path: FileName, OverwriteTarget -> Truth = False] -> Any", "writes a value into a new file as the language has it", Exact, disk::put_new).cite("no value").acts().examples(&[("Put[7, \"f\"]", "Null"), ("CompoundExpression[Put[{1, x}, \"f\"], ReadString[\"f\"]]", "\"{1, x}\\n\""), ("Put[7, \"example.txt\"]", "refused already"), ("CompoundExpression[Put[7, \"example.txt\", OverwriteTarget -> True], ReadString[\"example.txt\"]]", "\"7\\n\"")]),
    Entry::run("PutAppend[value: Any, path: FileName] -> Any", "adds a value at the end of a file", Exact, disk::put_more).cite("no value").acts().examples(&[("PutAppend[7, \"f\"]", "Null"), ("CompoundExpression[PutAppend[x, \"example.txt\"], ReadString[\"example.txt\"]]", "\"one\\ntwo\\nx\\n\"")]),
    Entry::run("WriteString[path: FileName, text: Text] -> Any", "adds a text at the end of a file", Exact, disk::write_text).cite("no value").acts().examples(&[("WriteString[\"f\", \"hi\"]", "Null"), ("CompoundExpression[WriteString[\"example.txt\", \"three\"], ReadString[\"example.txt\"]]", "\"one\\ntwo\\nthree\"")]),
    Entry::run("BinaryWrite[path: FileName, bytes: Any, OverwriteTarget -> Truth = False] -> Text", "writes bytes into a new file", Exact, disk::write_bytes).cite("no value").acts().examples(&[("{BinaryWrite[\"b\", {104, 105}], ReadString[\"b\"]}", "{\"b\", \"hi\"}"), ("BinaryWrite[\"b\", {300}]", "refused"), ("BinaryWrite[\"example.txt\", {104}]", "refused already"), ("{BinaryWrite[\"example.txt\", {104}, OverwriteTarget -> True], ReadString[\"example.txt\"]}", "{\"example.txt\", \"h\"}")]),
    Entry::run("DeleteFile[path: FileName] -> Any", "removes a file", Exact, disk::delete).cite("no value").acts().examples(&[("DeleteFile[\"example.txt\"]", "Null"), ("CompoundExpression[DeleteFile[\"example.txt\"], FileExistsQ[\"example.txt\"]]", "False"), ("DeleteFile[\"none.txt\"]", "refused There is no file")]),
    Entry::run("CopyFile[from: FileName, to: FileName, OverwriteTarget -> Truth = False] -> Text", "copies a file to a name that is free", Sourced, disk::copy).acts().examples(&[("{CopyFile[\"example.txt\", \"b.txt\"], ReadString[\"b.txt\"]}", "{\"b.txt\", \"one\\ntwo\\n\"}"), ("CopyFile[\"example.txt\", \"example.csv\"]", "refused already"), ("{CopyFile[\"example.txt\", \"example.csv\", OverwriteTarget -> True], ReadString[\"example.csv\"]}", "{\"example.csv\", \"one\\ntwo\\n\"}")]),
    Entry::run("RenameFile[from: FileName, to: FileName, OverwriteTarget -> Truth = False] -> Text", "gives a file another name that is free", Sourced, disk::rename).acts().examples(&[("{RenameFile[\"example.txt\", \"b.txt\"], FileNames[]}", "{\"b.txt\", {\"b.txt\", \"example.csv\"}}"), ("RenameFile[\"example.txt\", \"example.csv\"]", "refused already"), ("{RenameFile[\"example.txt\", \"example.csv\", OverwriteTarget -> True], FileNames[]}", "{\"example.csv\", {\"example.csv\"}}")]),
    Entry::run("CreateDirectory[path: FileName] -> Text", "makes a folder", Exact, disk::new_folder).cite("no value").acts().examples(&[("CreateDirectory[\"new\"]", "\"new\"")]),
    // ---------- not yet ----------
    Entry::planned("Directory[] -> Text", "the present folder"),
    Entry::planned("SetDirectory[path: Text] -> Text", "makes a folder the present one"),
    Entry::planned("ResetDirectory[] -> Text", "goes back to the folder before SetDirectory"),
    Entry::planned("ExpandFileName[path: Text] -> Text", "the whole path of a file"),
    Entry::planned("AbsoluteFileName[path: Text] -> Text", "the whole path of a file that exists"),
    Entry::planned("DeleteDirectory[path: Text] -> Any", "removes a folder"),
    Entry::planned("FileDate[path: Text] -> Any", "when a file was changed"),
    Entry::planned("OpenRead[path: Text] -> Any", "a file that stays open and is read piece by piece"),
    Entry::planned("OpenWrite[path: Text] -> Any", "a file that stays open and is written piece by piece"),
    Entry::planned("OpenAppend[path: Text] -> Any", "a file that stays open and is written at its end"),
    Entry::planned("StringToStream[text: Text] -> Any", "a text that is read as a file is"),
    Entry::planned("Read[stream: Any, what: Any = Expression] -> Any", "the next thing in an open file"),
    Entry::planned("Close[stream: Any] -> Any", "closes an open file"),
    Entry::planned("URLRead[address: Text] -> Any", "what an address on the network answers"),
    Entry::planned("RunProcess[command: Any] -> Any", "runs another program"),
]);
