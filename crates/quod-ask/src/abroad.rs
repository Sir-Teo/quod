//! Words that a school in another country uses, in short notes: "ggT von 24 und 36", "raíz cuadrada de 144". Only where one
//! word is enough to know what is meant; the answer stays English, and a note says how the word was read.
use crate::teller::Said;
use crate::words::fits;

/// What stands before one number or a list: the words, the question in front of the numbers, how many at least, and what the word means.
const BEFORE: &[(&str, &str, usize, &str)] = &[
    ("ggt|größter gemeinsamer teiler|grösster gemeinsamer teiler|groesster gemeinsamer teiler|mcd|máximo común divisor|maximo comun divisor|pgcd|plus grand commun diviseur|massimo comune divisore|ggd|grootste gemene deler|mdc|máximo divisor comum", "gcd of", 2, "the greatest common divisor"),
    ("kgv|kleinstes gemeinsames vielfaches|mcm|mínimo común múltiplo|minimo comun multiplo|ppcm|plus petit commun multiple|minimo comune multiplo|kleinste gemene veelvoud|mmc|mínimo múltiplo comum", "lcm of", 2, "the least common multiple"),
    ("primfaktorzerlegung|primfaktoren|descomposición en factores primos|descomposicion en factores primos|factores primos|décomposition en facteurs premiers|decomposition en facteurs premiers|facteurs premiers|scomposizione in fattori primi|priemfactoren", "prime factorization of", 1, "the prime factors"),
    ("teiler|divisores|diviseurs|divisori|delers", "divisors of", 1, "the divisors"),
    ("quersumme|suma de las cifras|suma de los dígitos|somme des chiffres", "digit sum of", 1, "the sum of the digits"),
    ("wurzel|quadratwurzel|raíz cuadrada|raiz cuadrada|racine carrée|racine carree|radice quadrata|raiz quadrada|vierkantswortel", "square root of", 1, "the square root"),
    ("kubikwurzel|dritte wurzel|raíz cúbica|raiz cubica|racine cubique|radice cubica", "cube root of", 1, "the cube root"),
    ("mittelwert|durchschnitt|arithmetisches mittel|media|media aritmética|promedio|moyenne|gemiddelde", "mean of", 2, "the mean"),
    ("zentralwert|mediana|médiane|mediane|mediaan", "median of", 2, "the median"),
    ("fakultät|fakultaet|factorial|factorielle|fattoriale", "factorial of", 1, "the factorial"),
    ("hälfte|haelfte|mitad|moitié|moitie|metà|helft", "half of", 1, "one half"),
];
/// Sentences with places in them.
pub(crate) const SENTENCES: &[(&str, &str, &str)] = &[
    ("(wie) (viel|wieviel) (ist|sind|cuánto-es|combien-font) # prozent|percento|procent|porcento von|vom|aus|di|van|de #", "$1% of $2", "percent"),
    ("(wie) (viel|wieviel) (ist|sind) # % von|vom|aus|van|di|de #", "$1% of $2", "percent"),
    ("(cuánto|cuanto) (es) (el) # por ciento de #", "$1% of $2", "percent"),
    ("(combien) (font) # pour cent de #", "$1% of $2", "percent"),
    ("(ein|1) drittel von #", "a third of $1", "one third"), ("(ein|1) viertel von #", "a quarter of $1", "one quarter"),
    ("(un) tercio de #", "a third of $1", "one third"), ("(un) tiers de #", "a third of $1", "one third"), ("(un) quart de #", "a quarter of $1", "one quarter"), ("(un) cuarto de #", "a quarter of $1", "one quarter"),
    ("# hoch #", "$1^$2", "to the power of"), ("# elevado a (la) #", "$1^$2", "to the power of"), ("# puissance #", "$1^$2", "to the power of"),
    ("# geteilt durch #", "$1 / $2", "divided by"), ("# dividido entre|por #", "$1 / $2", "divided by"), ("# divisé|divise par #", "$1 / $2", "divided by"), ("# gedeeld door #", "$1 / $2", "divided by"),
    ("# mal #", "$1 * $2", "times"), ("# fois #", "$1 * $2", "times"), ("# keer #", "$1 * $2", "times"),
    ("kürze|kürzen|kuerze|bruch-kürzen|simplifier|simplificar (den) (bruch) #", "simplify $1", "to cancel a fraction"), ("# kürzen|kuerzen|gekürzt", "simplify $1", "to cancel a fraction"),
    ("umfang (eines|vom|von) (einem) kreis|kreises (mit) (dem) radius #", "circumference of a circle with radius $1", "the way around"),
    ("umfang (eines|vom|von) (einem) kreis|kreises (mit) (dem) durchmesser #", "circumference of a circle with diameter $1", "the way around"),
    ("fläche|flächeninhalt|kreisfläche (eines|vom|von) (einem) (kreis|kreises) (mit) (dem) radius #", "area of a circle with radius $1", "the area"),
    ("fläche|flächeninhalt|kreisfläche (eines|vom|von) (einem) (kreis|kreises) (mit) (dem) durchmesser #", "area of a circle with diameter $1", "the area"),
    ("schriftlich|schriftliche (division|dividieren|multiplikation|multiplizieren|addition|addieren|subtraktion|subtrahieren) (von) #", "$1", "written work"),
    ("# schriftlich (gerechnet|rechnen|dividieren|dividiert|geteilt|multiplizieren|multipliziert|addieren|addiert|subtrahieren|subtrahiert)", "$1", "written work"),
];

/// The question in English, and what the page says about the word.
pub fn read(t: &str) -> Option<Said> {
    if t.len() > 120 || !t.contains(char::is_numeric) { return None }
    let number = |x: &str| x.strip_prefix('-').unwrap_or(x).split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let low = t.to_lowercase();
    let all = low.chars().count();
    let low = ["die ", "der ", "das ", "el ", "la ", "le ", "il ", "o "].iter().find_map(|a| low.strip_prefix(a)).unwrap_or(&low);
    let before = all - low.chars().count();
    for (words, to, least, means) in BEFORE.iter() {
        for word in words.split('|') {
            let Some(rest) = low.strip_prefix(word).and_then(|r| r.strip_prefix([' ', '(', ':'])) else { continue };
            let list: Vec<&str> = rest.split([' ', ',', ';', '(', ')', ':']).filter(|x| !matches!(*x, "" | "von" | "aus" | "der" | "zahlen" | "zahl" | "und" | "de" | "y" | "et" | "e" | "di" | "van" | "en" | "du" | "del" | "delle" | "=")).collect();
            if list.len() < *least || *least == 1 && list.len() > 1 || !list.iter().all(|x| number(x)) { return None }
            return Some((format!("{to} {}", list.join(", ")), Some(format!("\"{}\" was read as {means}", t.chars().skip(before).take(word.chars().count()).collect::<String>()))).into());
        }
    }
    SENTENCES.iter().find_map(|(p, to, means)| {
        let c = fits(t, p).into_iter().find(|c| c.iter().filter(|x| !x.is_empty()).all(|x| x.chars().all(|c| c.is_ascii_digit() || " .:/*+-,×÷".contains(c))))?;
        let q = c.iter().enumerate().fold(to.to_string(), |q, (k, v)| q.replace(&format!("${}", k + 1), v));
        let q = if *means == "written work" { written(&q)? } else { q };
        Some(Said::from((q, Some(format!("Read in English as \"{means}\"")))).by("abroad", p))
    })
}
/// The sum itself says which of the four it is. A colon divides, and so does the sign of a schoolbook
fn written(q: &str) -> Option<String> {
    let k = q.char_indices().skip(1).find(|c| "+-*×·:/÷".contains(c.1))?;
    let (a, b) = (q[..k.0].trim(), q[k.0 + k.1.len_utf8()..].trim());
    Some(match k.1 { '+' => format!("long addition of {a} + {b}"), '-' => format!("long subtraction of {a} - {b}"), '*' | '×' | '·' => format!("long multiplication of {a} * {b}"), _ => format!("german long division of {a} : {b}") })
}
#[cfg(test)]
mod tests {
    use super::read;
    #[test]
    fn words_of_other_schools() {
        for (q, a) in [
            ("ggT von 24 und 36", "gcd of 24, 36"), ("kgV(4, 6)", "lcm of 4, 6"), ("ggT 24 36 60", "gcd of 24, 36, 60"), ("MCD de 24 y 36", "gcd of 24, 36"), ("PPCM de 4 et 6", "lcm of 4, 6"), ("Quersumme von 1234", "digit sum of 1234"),
            ("raíz cuadrada de 144", "square root of 144"), ("Wurzel aus 144", "square root of 144"), ("die Hälfte von 90", "half of 90"), ("Mittelwert von 3, 4, 8", "mean of 3, 4, 8"), ("20 Prozent von 50", "20% of 50"), ("2 hoch 10", "2^10"),
            ("845 : 7 schriftlich", "german long division of 845 : 7"), ("23 * 45 schriftlich", "long multiplication of 23 * 45"), ("Umfang eines Kreises mit Radius 3", "circumference of a circle with radius 3"), ("ein Viertel von 60", "a quarter of 60"),
        ] {
            assert_eq!(read(q).map(|x| x.text).as_deref(), Some(a), "{q}");
        }
        for q in ["media 5", "gcd of 24 and 36", "mcm 250", "teiler", "factorial 5 minutes", "15% of 80", "mcd menu 2 for 5", "tiers 1, 2 and 3"] { assert_eq!(read(q), None, "{q}") }
    }
}
