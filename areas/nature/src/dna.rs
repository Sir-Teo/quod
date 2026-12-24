//! From DNA to RNA to protein, on plain text. The names are those of the Wolfram Language, where they work on objects.
use crate::genes::{done, rule};
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;

/// `ATG GCC`, `5'-atgc-3'`: at least three letters, DNA with T or RNA with U.
pub fn bases(t: &str) -> Option<Expr> {
    let t: String = t.trim().replace("5'", "").replace("3'", "").chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_ascii_uppercase();
    (t.len() > 2 && t.len() <= 100_000 && t.bytes().all(|b| b"ACGTU".contains(&b)) && !(t.contains('T') && t.contains('U'))).then(|| Expr::str(&t))
}
pub fn is_bases(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| bases(t).is_some_and(|b| b == *e))
}
fn strand(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
fn other(s: &str) -> String {
    let u = s.contains('U');
    s.chars().map(|c| match c { 'A' if u => 'U', 'A' => 'T', 'C' => 'G', 'G' => 'C', _ => 'A' }).collect()
}
pub fn complement(cx: &mut Cx, a: &[Expr]) -> R {
    let s = strand(&a[0]);
    cx.note(say!("Letter for letter, A with {t} and C with G. The other strand runs the other way: read from its own beginning (5' to 3') it is {r}", t = if s.contains('U') { "U" } else { "T" }, r = &*other(s).chars().rev().collect::<String>()));
    done(Expr::str(&other(s)))
}
pub fn reverse_complement(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The other strand, read in its own direction from 5' to 3'");
    done(Expr::str(&other(strand(&a[0])).chars().rev().collect::<String>()))
}
pub fn transcribe(cx: &mut Cx, a: &[Expr]) -> R {
    let s = strand(&a[0]);
    if s.contains('U') {
        return cx.refuse(No::Input, "This is RNA already: it has a U in it");
    }
    cx.note(say!("Taken as the coding strand, from 5' to 3': the RNA reads the same with U for T. If it is the template strand, read from 3' to 5', the RNA is {r}", r = &*other(s).replace('T', "U")));
    done(Expr::str(&s.replace('T', "U")))
}

/// The standard genetic code, NCBI translation table 1, for the codons in the order T, C, A, G.
const CODE: &[u8; 64] = b"FFLLSSSSYY**CC*WLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG";
const ORDER: &[u8; 4] = b"TCAG";
const ACIDS: &[(char, &str, &str)] = &[
    ('A', "Ala", "alanine"), ('R', "Arg", "arginine"), ('N', "Asn", "asparagine"), ('D', "Asp", "aspartic acid"), ('C', "Cys", "cysteine"), ('Q', "Gln", "glutamine"), ('E', "Glu", "glutamic acid"), ('G', "Gly", "glycine"), ('H', "His", "histidine"), ('I', "Ile", "isoleucine"),
    ('L', "Leu", "leucine"), ('K', "Lys", "lysine"), ('M', "Met", "methionine"), ('F', "Phe", "phenylalanine"), ('P', "Pro", "proline"), ('S', "Ser", "serine"), ('T', "Thr", "threonine"), ('W', "Trp", "tryptophan"), ('Y', "Tyr", "tyrosine"), ('V', "Val", "valine"), ('*', "Stop", "stop"),
];
fn acid(codon: &[u8]) -> &'static (char, &'static str, &'static str) {
    let at = |b: u8| ORDER.iter().position(|o| *o == if b == b'U' { b'T' } else { b }).unwrap_or(0);
    let c = CODE[at(codon[0]) * 16 + at(codon[1]) * 4 + at(codon[2])] as char;
    ACIDS.iter().find(|a| a.0 == c).unwrap_or(&ACIDS[20])
}
pub fn translate(cx: &mut Cx, a: &[Expr]) -> R {
    let s = strand(&a[0]);
    cx.spend(s.len() as u64)?;
    let v: Vec<_> = s.as_bytes().chunks_exact(3).map(acid).collect();
    let one: String = v.iter().map(|x| x.0).collect();
    cx.note(say!("In single letters {one}{more}", one = &*one.chars().take(300).collect::<String>(), more = if one.len() > 300 { " and so on" } else { "" }));
    cx.note("From the first letter on, three by three, by the standard genetic code; mitochondria and some microbes differ in a few places");
    match s.len() % 3 { 1 => cx.note("One letter is left over at the end"), 2 => cx.note("Two letters are left over at the end"), _ => {} }
    if v.iter().rev().skip(1).any(|x| x.0 == '*') { cx.note("A stop ends the protein: in a cell nothing behind it is translated") }
    if v.first().is_some_and(|x| x.0 != 'M') { cx.note("Proteins begin with ATG (AUG in RNA) as a rule, and this does not") }
    done(Expr::str(&v.iter().map(|x| x.1).collect::<Vec<_>>().join("-")))
}
pub fn codon(cx: &mut Cx, a: &[Expr]) -> R {
    let s = strand(&a[0]);
    if s.len() != 3 {
        return cx.refuse(No::Input, "A codon has three letters, such as AUG");
    }
    let x = acid(s.as_bytes());
    if x.0 == '*' { cx.note("It codes for no amino acid and ends the protein") } else { cx.note(say!("Short {three} or {one}", three = x.1, one = &*x.0.to_string())) }
    if x.0 == 'M' { cx.note("It is also where the protein begins") }
    cx.note("By the standard genetic code");
    done(Expr::str(x.2))
}
/// `leucine`, `Leu`; a single letter would be read into too many questions.
pub fn acid_name(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = match &*t { "aspartate" => "aspartic acid", "glutamate" => "glutamic acid", "a stop" | "stop codon" | "the end" => "stop", t => t };
    ACIDS.iter().find(|x| x.2 == t || x.1.eq_ignore_ascii_case(t)).map(|x| Expr::str(x.2))
}
pub fn is_acid(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| ACIDS.iter().any(|x| x.2 == t))
}
pub fn codons(cx: &mut Cx, a: &[Expr]) -> R {
    let name = strand(&a[0]);
    let mut v = vec![];
    for x in b"UCAG" {
        for y in b"UCAG" {
            v.extend(b"UCAG".iter().map(|z| [*x, *y, *z]).filter(|c| acid(c).2 == name).map(|c| Expr::str(std::str::from_utf8(&c).unwrap_or(""))));
        }
    }
    cx.note("As RNA, by the standard genetic code. In DNA there is a T for every U");
    done(Expr::list(v))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let s = strand(&a[0]);
    cx.spend(s.len() as u64)?;
    let n = |c: char| s.chars().filter(|x| *x == c).count() as i64;
    cx.note(say!("Letters in all: {n}", n = s.len() as i64));
    done(Expr::list(if s.contains('U') { "ACGU" } else { "ACGT" }.chars().map(|c| rule(&c.to_string(), Expr::from(n(c)))).collect()))
}
pub fn gc(cx: &mut Cx, a: &[Expr]) -> R {
    let s = strand(&a[0]);
    cx.spend(s.len() as u64)?;
    let n = s.bytes().filter(|b| b"GC".contains(b)).count() as i64;
    cx.note(say!("{n} of {all} letters are G or C", n, all = s.len() as i64));
    done(quod_area::unit::quantity(Expr::frac(100 * n, s.len() as i64), "%"))
}
