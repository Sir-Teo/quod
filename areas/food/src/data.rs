//! The table of foods. It is a text in the program, and nobody unpacks it before the first question about food.
use quod_area::{fold, pack, Pack};
use std::collections::HashMap;
use std::sync::OnceLock;

/// The figures in a line, in the order of tools/build.py: unit, names (the first is shown), the name in a sentence.
/// From `SALT` on they are worked out from the others.
pub const FIGURES: &[(&str, &str)] = &[
    ("kcal", "energy,calories,calorie,kcal,cal,cals,food energy,energy content"), ("g", "protein,proteins"), ("g", "fat,total fat,fats"), ("g", "carbohydrates,carbs,carb,carbohydrate,total carbs"),
    ("g", "fibre,fiber,dietary fiber,dietary fibre,roughage"), ("g", "sugars,sugar,total sugar"), ("g", "saturated fat,saturated fats,saturates,saturated fatty acids,sat fat"), ("g", "monounsaturated fat,monounsaturated fats,monounsaturates"),
    ("g", "polyunsaturated fat,polyunsaturated fats,polyunsaturates"), ("mg", "cholesterol"), ("g", "water,moisture"), ("mg", "sodium,na"), ("mg", "calcium"), ("mg", "iron"), ("mg", "magnesium"), ("mg", "phosphorus"), ("mg", "potassium"), ("mg", "zinc"),
    ("mg", "copper"), ("mg", "manganese"), ("ug", "selenium"), ("ug", "vitamin A"), ("mg", "vitamin C,ascorbic acid,vit c"), ("ug", "vitamin D,vit d"), ("mg", "vitamin E,vit e"), ("ug", "vitamin K,vit k"), ("mg", "vitamin B1,thiamin,thiamine,b1"),
    ("mg", "vitamin B2,riboflavin,b2"), ("mg", "vitamin B3,niacin,b3"), ("mg", "vitamin B5,pantothenic acid,b5"), ("mg", "vitamin B6,b6"), ("ug", "folate,folic acid,vitamin b9,b9"), ("ug", "vitamin B12,b12"), ("mg", "caffeine"), ("g", "alcohol,ethanol,pure alcohol"),
    ("g", "salt"), ("g", "net carbohydrates,net carbs,digestible carbs"), ("kJ", "energy in kilojoules,kilojoules,kilojoule,kj,kilo joules"),
];
pub const SALT: usize = 35;
pub const NET: usize = 36;
pub const KJ: usize = 37;

pub struct Food {
    pub names: &'static str,
    pub usda: &'static str,
    pub id: &'static str,
    pub group: u8,
    line: usize,
}
/// Figures and portions of a food: a text of its own, because most questions only want to know whether something is a food.
/// The page fetches it for the first question that wants to know more.
static LINES: Pack = pack!("figures.txt");
fn amounts(line: usize) -> (&'static str, &'static str) {
    static ALL: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    ALL.get_or_init(|| LINES.text().lines().filter_map(|l| l.split_once('|')).collect())[line]
}
impl Food {
    pub fn name(&self) -> &'static str {
        self.names.split(',').next().unwrap_or(self.names)
    }
    /// How much is in 100 g. None if the table has no figure, which is not the same as nothing.
    pub fn per_100(&self, n: usize) -> Option<f64> {
        match n {
            SALT => self.per_100(11).map(|x| x * 2.5 / 1000.0),
            NET => Some((self.per_100(3)? - self.per_100(4)?).max(0.0)),
            KJ => self.per_100(0).map(|x| x * 4.184),
            _ => amounts(self.line).0.split(',').nth(n)?.parse().ok(),
        }
    }
    /// Names and grams of household portions. A star marks what "one" of it means.
    pub fn portions(&self) -> impl Iterator<Item = (&'static str, f64)> {
        amounts(self.line).1.split(';').filter_map(|p| p.rsplit_once('=')).filter_map(|(a, g)| Some((a, g.parse().ok()?)))
    }
}

/// The page fetches it when a question may name a food.
static FOODS: Pack = pack!("foods.txt");
pub fn foods() -> &'static [Food] {
    static ALL: OnceLock<Vec<Food>> = OnceLock::new();
    ALL.get_or_init(|| {
        FOODS.text().lines().enumerate().filter_map(|(line, l)| {
            let mut p = l.split('|');
            Some(Food { names: p.next()?, usda: p.next()?, id: p.next()?, group: p.next()?.parse().ok()?, line })
        }).collect()
    })
}

/// One form for one and many: eggs, egg. It need not be a word, only the same for both.
pub fn stem(w: &str) -> String {
    let cut = |n: usize| w[..w.len() - n].to_string();
    if w == "leaves" { "leaf".into() } else if w == "halves" { "half".into() } else if w == "loaves" { "loaf".into() }
    else if w.ends_with("ies") { cut(3) + "y" } else if w.ends_with("ie") { cut(2) + "y" }
    else if ["oes", "sses", "shes", "ches", "xes"].iter().any(|e| w.ends_with(e)) { cut(2) }
    else if w.len() > 2 && w.ends_with('s') && !["ss", "us", "is"].iter().any(|e| w.ends_with(e)) { cut(1) } else { w.into() }
}
/// The words of a name. Without their order "raw carrots" and "carrots, raw" are the same.
fn key(t: &str, sorted: bool) -> String {
    let t = fold(t).replace(['\'', '\u{2019}'], "");
    let mut w: Vec<String> = t.split(|c: char| !c.is_alphanumeric() && c != '%').filter(|w| !w.is_empty() && !["the", "of", "a", "an"].contains(w)).map(stem).collect();
    if sorted { w.sort() }
    w.join(" ")
}
fn index() -> &'static HashMap<String, usize> {
    static KEYS: OnceLock<HashMap<String, usize>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut m = HashMap::new();
        for (i, f) in foods().iter().enumerate() {
            for n in f.names.split(',').chain([f.usda]) {
                m.entry(key(n, true)).or_insert(i);
                // Milk chocolate is not chocolate milk
                m.insert(format!("={}", key(n, false)), i);
            }
        }
        m
    })
}
/// For the index: a text without one of these is none of this kind.
pub fn food_names(f: &mut dyn FnMut(&str)) {
    foods().iter().for_each(|x| x.names.split(',').chain([x.usda]).for_each(&mut *f))
}
pub fn find(t: &str) -> Option<&'static Food> {
    index().get(&format!("={}", key(t, false))).or_else(|| index().get(&key(t, true))).map(|i| &foods()[*i])
}
/// Foods with a word in common, those with the most of them first.
pub fn near(t: &str) -> Vec<&'static str> {
    let k = key(t, true);
    let want: Vec<&str> = k.split(' ').filter(|w| w.len() > 2).collect();
    let mut hits: Vec<(usize, &str)> = foods().iter().flat_map(|f| f.names.split(',')).filter_map(|n| {
        let has = key(n, true);
        let n_in = has.split(' ').filter(|w| want.contains(w)).count();
        (n_in > 0).then(|| (n_in * 100 - has.len().min(99), n))
    }).collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0));
    hits.into_iter().map(|h| h.1).take(4).collect()
}

/// The number of a nutrient by one of its names.
pub fn figure(t: &str) -> Option<usize> {
    let t = fold(t).trim().replace("omega 3", "omega-3");
    let t = t.strip_prefix("total ").filter(|r| *r != "fat").unwrap_or(&t);
    FIGURES.iter().position(|(_, names)| names.split(',').any(|n| n.eq_ignore_ascii_case(t)))
}
/// For the index: a text without one of these is none of this kind.
pub fn figure_names(f: &mut dyn FnMut(&str)) {
    FIGURES.iter().for_each(|x| x.1.split(',').for_each(&mut *f))
}
pub fn figure_name(n: usize) -> &'static str {
    FIGURES[n].1.split(',').next().unwrap_or("")
}

/// Groups for "which nuts have the most iron": words, categories of the USDA, words that have to be in the name or the
/// description, words that must not.
pub const GROUPS: &[(&str, &[u8], &str, &str)] = &[
    ("foods,food,all foods,things to eat", &[1, 5, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25], "", "dried|dry|powder|flour|extract"),
    ("fruits,fruit,fresh fruit,fresh fruits", &[9], "", "juice|dried|canned|frozen|sauce|olives|maraschino|syrup|peel|raisin|dates|currants, zante|fried|boiled"),
    ("vegetables,vegetable,veg,veggies,raw vegetables", &[11], "raw", "seaweed|juice"),
    ("cooked vegetables", &[11], "cooked|boiled|baked", ""),
    ("nuts,nut", &[12, 16], "nuts,|peanuts,", "butter|paste|coconut|oil"),
    ("seeds,seed", &[12], "seeds,", "butter"),
    ("nuts and seeds", &[12, 16], "nuts,|peanuts,|seeds,", "butter|paste|coconut|oil"),
    ("fish,fishes", &[15], "fish,", "roe|caviar|sticks|surimi|salad|raw"),
    ("seafood,fish and seafood", &[15], "", "caviar|sticks|surimi|salad|raw"),
    ("meats,meat,cooked meat", &[5, 10, 13, 17], "", "raw|unprepared|liver"),
    ("cheeses,cheese", &[1], "cheese", ""),
    ("dairy products,dairy,dairy foods", &[1], "", "egg|butter|human"),
    ("beans,legumes,pulses,beans and lentils", &[16], "mature seeds, cooked|cooked, boiled", ""),
    ("grains,cooked grains,cereals", &[20], "cooked", ""),
    ("breads,bread", &[18], "bread,|bagels|tortillas|muffins, plain|rolls,", "crumbs"),
    ("cakes and biscuits,cakes,cookies,biscuits,pastries", &[18], "cake,|cookies|pie,|doughnuts|danish|muffins|cream puff|croissants", ""),
    ("sweets,candy,candies,sweets and candy", &[19], "", "sugars"),
    ("breakfast cereals,breakfast cereal", &[8], "ready-to-eat", ""),
    ("oils,oil,fats,fats and oils", &[4], "oil,|fat,|lard|margarine|shortening", ""),
    ("drinks,drink,beverages,beverage", &[14], "", "powder"),
    ("fast food,fast foods", &[21], "", ""),
    ("soups,soup", &[6], "soup,", "dry"),
    ("spices,spice,herbs,herbs and spices", &[2], "", "salt|vinegar|vanilla|mustard, prepared|capers|horseradish"),
];
pub fn group(t: &str) -> Option<usize> {
    let t = fold(t);
    let t = t.trim().trim_start_matches("the ");
    GROUPS.iter().position(|g| g.0.split(',').any(|n| n == t))
}
pub fn members(g: usize) -> impl Iterator<Item = &'static Food> {
    let (_, cats, with, without) = GROUPS[g];
    let has = |f: &Food, w: &str| { let d = f.usda.to_ascii_lowercase(); w.split('|').any(|p| !p.is_empty() && d.contains(p)) };
    let mut seen = std::collections::HashSet::new();
    foods().iter().filter(move |f| cats.contains(&f.group) && (with.is_empty() || has(f, with)) && !has(f, without) && !(g == 0 && f.names.split(',').any(|n| n.starts_with("dry ") || n.starts_with("dried "))) && seen.insert(f.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_name_finds_its_own_food() {
        let lost: Vec<_> = foods().iter().flat_map(|f| f.names.split(',').map(move |n| (n, f))).filter(|(n, f)| find(n).is_none_or(|g| g.usda != f.usda)).map(|(n, f)| format!("{n}: {}", f.usda)).collect();
        assert!(lost.is_empty(), "{lost:#?}");
        assert!(foods().iter().all(|f| f.per_100(0).is_some() && f.portions().all(|p| p.1 > 0.0)));
    }
}
