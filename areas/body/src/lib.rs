//! The body in numbers. Every answer names its formula, gives a range where people differ, and is no diagnosis. Nothing
//! here says how much of a medicine to take.
//!
//! Typical questions: bmi 180 cm 75 kg | calories burned running 30 minutes 70 kg | due date for last period 3 march |
//! glucose 100 mg/dl in mmol/l
//! Truth: Worked examples from the papers; a second formula for the same quantity shows the spread
//! Traps: Always a range and the name of the formula, no diagnosis and no dose; adults and children differ; every entry
//! read by a doctor or a nurse before it answers
//! Later: Growth curves (CDC tables, public domain), more languages of laboratories
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("body", "Body and health", &[
    // ---------- size and weight ----------
    Entry::planned("BodyMassIndex[mass: Mass, height: Length] -> Number", "weight in kilograms divided by the square of the height in metres, for adults").ask(&["bmi {height} {mass}", "bmi {mass} {height}", "body mass index (of|for|) {height} (and|) {mass}"]),
    Entry::planned("BodyMassClass[index: Number] -> Text", "the class of the World Health Organization for adults").ask(&["bmi class (of|for) {index}"]),
    Entry::planned("HealthyMassRange[height: Length] -> List", "the weights with an index from 18.5 to 25").ask(&["healthy weight (for|at) {height}", "ideal weight (for|at) {height}"]),
    Entry::planned("BodySurface[mass: Mass, height: Length] -> Surface", "the skin of a body, by Du Bois and by Mosteller").ask(&["body surface (area|) (of|for|) {height} (and|) {mass}"]),
    Entry::planned("LeanBodyMass[mass: Mass, height: Length, sex: Words] -> Mass", "the weight without fat, by Boer"),
    Entry::planned("WaistHeightRatio[waist: Length, height: Length] -> Number", "waist divided by height").ask(&["waist {waist} height {height}"]),
    Entry::planned("WaistHipRatio[waist: Length, hip: Length] -> Number", "waist divided by hip").ask(&["waist {waist} hip {hip}"]),
    Entry::planned("BodyFatNavy[height: Length, neck: Length, waist: Length, sex: Words, Hip -> Any = 0] -> Number", "part of fat, by the method of the US Navy").ask(&["body fat {sex} {height} neck {neck} waist {waist}"]),
    Entry::planned("BodyFatFromIndex[index: Number, age: Integer, sex: Words] -> Number", "part of fat, by Deurenberg, with a wide range"),
    Entry::planned("AdultHeight[mother: Length, father: Length, sex: Words] -> Length", "how tall a child may become, from the middle of its parents").ask(&["height of a {sex} with parents {mother} and {father}"]),
    // ---------- energy ----------
    Entry::planned("RestingEnergy[mass: Mass, height: Length, age: Integer, sex: Words] -> Power", "what a body uses at rest in a day, by Mifflin and St Jeor and by Harris and Benedict").ask(&["(basal metabolic rate|bmr) {sex} {age} {height} {mass}"]),
    Entry::planned("DailyEnergy[mass: Mass, height: Length, age: Integer, sex: Words, activity: Words] -> Power", "what a body uses in a day"),
    Entry::planned("ActivityEnergy[activity: Words, t: Time, mass: Mass] -> Energy", "what an activity uses").ask(&["calories burned {activity} {t} {mass}", "calories burned {activity} for {t} at {mass}"]),
    Entry::planned("WalkingEnergy[mass: Mass, s: Length] -> Energy", "what a way on foot uses, by a formula of the American College of Sports Medicine").ask(&["calories burned walking {s} at {mass}"]),
    Entry::planned("MassChangeTime[change: Mass, each: Energy] -> Time", "how long a change of weight takes, with its limits").ask(&["how long to lose {change} at {each} a day"]),
    Entry::planned("WaterNeed[mass: Mass] -> Volume", "the water that adults drink in a day, as authorities estimate it").ask(&["how much water should {mass} drink"]),
    // ---------- heart and training ----------
    Entry::planned("MaximalPulse[age: Integer] -> Frequency", "the highest pulse to expect: 220 minus age, and by Tanaka").ask(&["(maximum|maximal|max) heart rate (at|for|) age {age}"]),
    Entry::planned("PulseZones[age: Integer, Resting -> Any = 0] -> List", "pulse for easy to hard training, by Karvonen where the resting pulse is given").ask(&["(target heart rate|heart rate zones|pulse zones) (at|for|) age {age}"]),
    Entry::planned("OxygenUptake[way: Length] -> Number", "the largest oxygen uptake from a run of 12 minutes, by Cooper").ask(&["vo2max from {way} in 12 minutes"]),
    Entry::planned("OneRepetitionMaximum[mass: Mass, times: Integer] -> Mass", "the most that could be lifted once, by Epley and by Brzycki").ask(&["one rep max {mass} {times} (reps|times)"]),
    Entry::planned("MeanArterialPressure[high: Number, low: Number] -> Number", "the mean blood pressure over a beat").ask(&["mean arterial pressure {high} over {low}"]),
    Entry::planned("BloodPressureClass[high: Number, low: Number] -> Text", "the classes of the European and of the American societies side by side").ask(&["blood pressure {high} over {low}"]),
    // ---------- pregnancy and cycle ----------
    Entry::planned("DueDate[last: DateObject] -> DateObject", "280 days after the last period, with the range in which most children are born").ask(&["due date (for|with|if|) last period {last}"]),
    Entry::planned("PregnancyWeek[last: DateObject, day: Any = 0] -> Any", "the week and day of a pregnancy").ask(&["week of pregnancy with last period {last}"]),
    Entry::planned("ConceptionDates[last: DateObject] -> List", "the days on which a pregnancy most likely began"),
    Entry::planned("FertileDays[last: DateObject, cycle: Integer = 28] -> List", "the days before the middle of a cycle; no way to avoid a pregnancy").ask(&["fertile days with last period {last}"]),
    // ---------- alcohol ----------
    Entry::planned("AlcoholMass[v: Volume, percent: Number] -> Mass", "the pure alcohol in a drink").ask(&["alcohol in {v} (at|with|of) {percent} percent"]),
    Entry::planned("AlcoholUnits[v: Volume, percent: Number] -> Number", "British units of 8 g; other countries count otherwise").ask(&["units of alcohol in {v} (at|with|of) {percent} percent"]),
    Entry::planned("BloodAlcohol[alcohol: Mass, mass: Mass, sex: Words, t: Time] -> Any", "a range, by Widmark; it never says that somebody may drive").ask(&["blood alcohol {alcohol} {mass} {sex} (after|) {t}"]),
    Entry::planned("SoberTime[level: Number] -> Any", "the range of time until no alcohol is left").ask(&["how long until sober from {level}"]),
    // ---------- values from a laboratory; units are changed and nothing is judged ----------
    Entry::planned("LabConvert[substance: Words, value: Quantity, unit: Text] -> Quantity", "from grams to moles and back, through the molar mass").ask(&["lab value {substance} {value} in {unit}"]),
    Entry::planned("GlucoseFromHbA1c[percent: Number] -> Any", "the mean sugar in the blood that belongs to a long-term value").ask(&["average glucose for hba1c {percent}"]),
    Entry::planned("HbA1cUnits[percent: Number] -> Quantity", "from percent to mmol/mol, by the IFCC").ask(&["hba1c {percent} in mmol/mol"]),
    Entry::planned("LdlCholesterol[total: Quantity, hdl: Quantity, triglycerides: Quantity] -> Quantity", "by Friedewald, for triglycerides below 400 mg/dL").ask(&["ldl from total {total} hdl {hdl} triglycerides {triglycerides}"]),
    Entry::planned("AnionGap[sodium: Number, chloride: Number, bicarbonate: Number] -> Number", "the difference between measured ions"),
    Entry::planned("CorrectedCalcium[calcium: Quantity, albumin: Quantity] -> Quantity", "the calcium that a normal albumin would give"),
    Entry::planned("SerumOsmolality[sodium: Number, glucose: Number, urea: Number] -> Number", "from sodium, sugar and urea"),
    // ---------- formulas of the clinic, for people of the trade, each with its paper and its limits ----------
    Entry::planned("CreatinineClearance[age: Integer, mass: Mass, creatinine: Quantity, sex: Words] -> Any", "by Cockcroft and Gault").ask(&["creatinine clearance {sex} {age} {mass} creatinine {creatinine}"]),
    Entry::planned("FiltrationRate[creatinine: Quantity, age: Integer, sex: Words] -> Any", "the work of the kidneys, by the CKD-EPI formula of 2021").ask(&["(egfr|gfr) {sex} {age} creatinine {creatinine}"]),
    Entry::planned("DripRate[v: Volume, t: Time, drops: Integer = 20] -> Frequency", "drops per minute of an infusion").ask(&["drip rate {v} in {t}"]),
    Entry::planned("QtCorrected[qt: Time, rr: Time] -> Time", "by Bazett and by Fridericia"),
    Entry::planned("GlasgowComaScale[eyes: Integer, speech: Integer, movement: Integer] -> Integer", "the sum of three observations"),
    Entry::planned("ApgarScore[points: List] -> Integer", "the sum of five observations of a newborn child"),
    // ---------- tests and chance ----------
    Entry::planned("TestResultChance[prevalence: Number, sensitivity: Number, specificity: Number] -> List", "what a positive and a negative result mean, by Bayes").ask(&["positive test {prevalence} {sensitivity} {specificity}", "chance of being ill after a positive test with {prevalence} ill, {sensitivity} sensitivity and {specificity} specificity"]),
    Entry::planned("TestResultPlot[prevalence: Number, sensitivity: Number, specificity: Number] -> Drawing", "the same as a picture of 1000 people"),
    Entry::planned("NumberNeededToTreat[with: Number, without: Number] -> Number", "how many people have to be treated for one to be helped").ask(&["number needed to treat {with} versus {without}"]),
    Entry::planned("RelativeRisk[with: Number, without: Number] -> List", "the relative and the absolute difference side by side").ask(&["relative risk of {with} versus {without}"]),
    // ---------- eyes and ears ----------
    Entry::planned("VisualAcuity[value: Text] -> Any", "20/40, 6/12 and 0.5 are the same").ask(&["{value} vision (in|as) (metric|decimal)"]),
    Entry::planned("LensFocus[strength: Number] -> Length", "the focal length of glasses").ask(&["focal length of {strength} (dioptres|diopters)"]),
    Entry::planned("ContactLensPower[strength: Number, distance: Length] -> Number", "glasses and contact lenses of the same effect"),
    Entry::planned("SafeNoiseTime[level: Number] -> Time", "how long a sound level is allowed in a day of work").ask(&["safe time at {level} dB", "how long is {level} dB safe"]),
    // Somebody may act on these numbers
]).expert("a doctor or a nurse");
