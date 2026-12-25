//! The ground and the air: earthquakes, volcanoes, minerals, the ages of the Earth, climate of towns, carbon dioxide, gravity and
//! the compass.
//!
//! Typical questions: strongest earthquake ever | average temperature in rome in july | rainfall in seattle | hardness of quartz |
//! when was the jurassic | what happened 66 million years ago | co2 in 1980 | gravity in mexico city
//! Truth: catalogs of the USGS and of NOAA NCEI, the chart of the International Commission on Stratigraphy, NOAA's normals and
//! measurements; the magnetic field against the test values published with the World Magnetic Model
//! Traps: A magnitude is a logarithm; old numbers of deaths are estimates; a climate is a mean and no forecast; a warming needs
//! the years it is compared with; magnetic north moves
//! Later: Tides, earthquakes of the last days, heights of any place, rocks, soils
//!
//! Where a place lies is asked of the area `maps`. The standard atmosphere and dew points belong to `heat`, other planets to
//! `planets`.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Machine, Basis::Sourced, Entry};
mod air;
mod ground;
mod magnet;
mod stone;

const USGS: &str = "USGS, ANSS Comprehensive Earthquake Catalog";
const NCEI: &str = "NOAA NCEI/WDS Global Significant Earthquake Database, doi 10.7289/V5TD9V7K, and Significant Volcanic Eruptions, doi 10.7289/V5JW8BSH";
const ICS: &str = "International Chronostratigraphic Chart 2026-06, International Commission on Stratigraphy";
const CLIMATE: &str = "NOAA U.S. Climate Normals 1991-2020; CHELSA V2.1 climatologies 1981-2010 (Karger et al. 2017)";
const GUTENBERG: &str = "B. Gutenberg, C. F. Richter, Bull. Seism. Soc. Am. 46 (1956), 105-145: log E = 1.5 M + 4.8 in joules";
const GML: &str = "NOAA Global Monitoring Laboratory, Trends in CO2";
const GISS: &str = "NASA GISS, GISTEMP v4";
const WGS: &str = "NGA.STND.0036, World Geodetic System 1984, gravity formula";
const WMM: &str = "WMM2025, NOAA NCEI and British Geological Survey, with its published test values";
const STONES: &str = "Wikidata; F. Mohs 1812 for the scale";

pub const AREA: Area = Area::new("earth", "The Earth", &[
    // ---------- kinds ----------
    Entry::kind("QuakeMagnitude", "the magnitude of an earthquake", ground::is_magnitude).read(quod_area::unit::exact).samples(&[("6.5", "13/2"), ("9", "9")]),
    Entry::kind("GroundList", "the strongest or deadliest earthquakes and eruptions, the highest volcanoes, of a country or of some years", ground::is_top).read(ground::read_top).said(ground::said_top).short(ground::said_top).cards(&[("On the map", "GroundMap[#]")]).samples(&[("strongest earthquakes in japan", "GroundRanking[\"earthquake\", \"strongest\", \"japan\", -9999, 9999, 10]"), ("deadliest eruption since 1900", "GroundRanking[\"eruption\", \"deadliest\", \"the world\", 1900, 9999, 1]"), ("volcanoes in italy", "GroundRanking[\"volcano\", \"highest\", \"italy\", -9999, 9999, 10]")]),
    Entry::kind("GroundEvent", "earthquake, eruption or volcano", ground::is_what).samples(&[("", "\"volcano\"")]),
    Entry::kind("GroundOrder", "strongest, deadliest or highest", ground::is_order).samples(&[("", "\"deadliest\"")]),
    Entry::kind("VolcanoName", "the name of a volcano", ground::is_name).read(ground::read_name).samples(&[("vesuvius", "\"vesuvius\""), ("mount etna", "\"mount etna\"")]),
    Entry::kind("EarthAge", "an age of the Earth, such as the Jurassic", ground::is_age).read(ground::read_age).samples(&[("the jurassic", "\"Jurassic\""), ("holocene", "\"Holocene\"")]).cards(&[("When", "AgeSpan[#]")]),
    Entry::kind("LongAgo", "so many million years ago", ground::is_ago).read(ground::read_ago).said(ground::said_ago).samples(&[("66 million years ago", "66"), ("10,000 years ago", "1/100")]),
    Entry::kind("EarthEvent", "something that happened in the past of the Earth", ground::is_event).read(ground::read_event).samples(&[("permian extinction", "\"permian extinction\""), ("ice age", "\"last ice age\"")]),
    Entry::kind("Mineral", "a mineral or a gem", stone::is).read(stone::read).samples(&[("quartz", "\"Quartz\""), ("rubies", "\"Ruby\"")]).cards(&[("In short", "MineralData[#]")]),
    Entry::kind("HardThing", "a mineral, glass, a steel nail or a fingernail", stone::is_any).read(stone::read_any).samples(&[("glass", "\"Glass\""), ("diamond", "\"Diamond\"")]),
    Entry::kind("ClimateExtreme", "warmest, coldest, wettest or driest", air::is_extreme).read(air::read_extreme).samples(&[("hottest", "\"warmest\""), ("wettest", "\"wettest\"")]),
    // ---------- earthquakes ----------
    Entry::run("EarthquakeEnergy[magnitude: QuakeMagnitude] -> Energy", "the energy that an earthquake sends out as waves", Machine, ground::energy).cite(GUTENBERG).units(&["J"])
        .ask(&["(energy|energy released) (of|in|by) (a|an|) (magnitude|m) {magnitude} (earthquake|quake)", "(energy|energy released) (of|in|by) (a|an) earthquake (of|with) magnitude {magnitude}", "how much energy (does|is released by|is in|has) (a|an|) magnitude {magnitude} earthquake (release|have|)", "(energy|energy released) (of|by|in) (a|an) {magnitude} (earthquake|quake)", "earthquake energy magnitude {magnitude}"]).cards(&[("What people notice", "EarthquakeEffect[magnitude]")])
        .examples(&[("energy of a magnitude 6 earthquake", "Quantity[63100000000000, \"J\"]"), ("EarthquakeEnergy[9.5]", "Quantity[1.12*^19, \"J\"]"), ("EarthquakeEnergy[14]", "refused the magnitude")]),
    Entry::run("EarthquakeRatio[a: QuakeMagnitude, b: QuakeMagnitude] -> List", "how much stronger one magnitude is than another", Machine, ground::compare).cite(GUTENBERG)
        .ask(&["how much more energy (has|does|is in|is released by) (a|an|) [magnitude] {a} [earthquake] (have|release|) (than|compared to) (a|an|) [magnitude] {b} [earthquake]", "how much (stronger|bigger|more powerful|more energy) is (a|an|) [magnitude] {a} [earthquake] (than|compared to|compared with) (a|an|) [magnitude] {b} [earthquake]", "(compare|difference between) [a] [an] magnitude {a} (and|with|to) [a] [an] [magnitude] {b} (earthquake|earthquakes|)", "magnitude {a} (vs|versus|compared to) [magnitude] {b} [earthquake]"])
        .examples(&[("EarthquakeRatio[8.7, 5.8]", "{\"the ground swings more by a factor of\" -> 794, \"the energy is larger by a factor of\" -> 22400}"), ("how much stronger is magnitude 7 than magnitude 5", "{\"the ground swings more by a factor of\" -> 100, \"the energy is larger by a factor of\" -> 1000}"), ("EarthquakeRatio[6, 6]", "refused equally strong")]),
    Entry::run("EarthquakeEffect[magnitude: QuakeMagnitude] -> Text", "what people notice of an earthquake of this magnitude", Sourced, ground::felt).cite("USGS, Magnitude / Intensity Comparison")
        .ask(&["(what does|how does) (a|an|) magnitude {magnitude} earthquake (feel like|do|feel)", "how (bad|strong|dangerous|serious) is (a|an|) [magnitude] {magnitude} (earthquake|quake)", "(damage|effects|effect) (of|by) (a|an|) magnitude {magnitude} earthquake"])
        .examples(&[("what does a magnitude 5 earthquake feel like", "\"everybody feels it; plaster falls, badly built houses are damaged\""), ("EarthquakeEffect[2.5]", "\"hardly anybody feels it; instruments record it\""), ("EarthquakeEffect[3.5]", "\"a few people feel it, mostly on upper floors; it is like a passing truck\""), ("EarthquakeEffect[4.5]", "\"many feel it; dishes and windows rattle, at most small damage\""), ("EarthquakeEffect[6.5]", "\"badly built houses are damaged heavily, well built ones a little to moderately\""), ("EarthquakeEffect[8]", "\"heavy damage; many buildings collapse near it\"")]),
    Entry::run("GroundRanking[what: GroundEvent, by: GroundOrder, place: Words = \"the world\", from: Integer = -9999, to: Integer = 9999, count: Integer = 10] -> List", "the strongest and deadliest earthquakes and eruptions and the highest volcanoes, of a country and of some years", Sourced, ground::top).cite(USGS).cite(NCEI)
        .examples(&[("strongest earthquake ever", "{\"22 May 1960, Great Chilean Earthquake (Valdivia Earthquake)\" -> 19/2}"), ("GroundRanking[\"earthquake\", \"deadliest\", \"the world\", -9999, 9999, 1]", "{\"23 January 1556, China: Shaanxi Province\" -> 830000}"), ("GroundRanking[\"earthquake\", \"strongest\", \"Japan\", 2000, 2020, 2]", "{\"11 March 2011, Great Tohoku Earthquake, Japan\" -> 91/10, \"25 September 2003, Tokachi-Oki Earthquake\" -> 204/25}"), ("deadliest volcanic eruption", "{\"Tambora, 10 April 1815\" -> 60000}"), ("highest volcano in italy", "{\"Etna\" -> Quantity[3357, \"m\"]}"), ("GroundRanking[\"earthquake\", \"strongest\", \"Japan\", 1600, 1700]", "refused deadliest earthquakes")]),
    Entry::run("GroundMap[list: GroundList] -> Drawing", "a map with these earthquakes, eruptions or volcanoes", Sourced, ground::on_map).cite(USGS).cite(NCEI)
        .examples(&[("Head[GroundMap[GroundRanking[\"earthquake\", \"strongest\", \"Chile\"]]]", "Drawing"), ("First[Select[GroundMap[GroundRanking[\"earthquake\", \"strongest\", \"Chile\"]][[1]], First[#] == \"text\" &]]", "{\"text\", {-4.672, -442.991}, \"8.2 in 1906\", \"ink\", 1}")]),
    Entry::run("EarthquakesPerYear[] -> List", "how many strong earthquakes there are in a year", Sourced, ground::how_many).cite(USGS)
        .ask(&["how many (earthquakes|quakes|strong earthquakes) (are there|happen|occur) (in||) (a|per|each|every) year", "how many (earthquakes|quakes|strong earthquakes) (per|in a|a|each|every) year", "how (often|frequent) (are|do) (earthquakes|strong earthquakes|big earthquakes) (happen|occur|)", "(number of|) earthquakes per year"])
        .examples(&[("how many earthquakes are there in a year", "{\"magnitude 8 and more\" -> 4/5, \"magnitude 7 to 7.9\" -> 13, \"magnitude 6 to 6.9\" -> 126}")]),
    Entry::planned("LatestEarthquakes[] -> List", "earthquakes of the last days; the tables here end when this edition was made, so see the page of the USGS")
        .ask(&["(latest|last|recent|newest|most recent) (earthquake|earthquakes)", "(earthquake|earthquakes) (today|now|this week|right now)", "when was the last earthquake", "was there an earthquake today"]),
    // ---------- volcanoes ----------
    Entry::run("VolcanoData[name: VolcanoName] -> List", "where a volcano is, how high, of which form, and when it erupted", Sourced, ground::volcano).cite(NCEI)
        .ask(&["(volcano|the volcano) {name}", "when did {name} last erupt", "last eruption of {name}", "when did {name} erupt", "(eruptions|great eruptions|eruption) of {name}", "is {name} (an active volcano|still active|an extinct volcano|a volcano)", "{name} (volcano|eruption|eruptions|last eruption)", "facts about [the] volcano {name}"])
        .examples(&[("VolcanoData[\"Vesuvius\"]", "{\"volcano\" -> \"Vesuvius\", \"height\" -> Quantity[1281, \"m\"], \"form\" -> \"Complex volcano\", \"last known eruption\" -> \"between 1900 and 1963\", \"great eruptions\" -> {\"25 August 79, explosivity 5, 2100 deaths\", \"16 December 1631, explosivity 5, 4000 deaths\"}}"), ("VolcanoData[\"Xyzzy\"]", "refused no volcano of the name")]),
    // ---------- ages ----------
    Entry::run("AgeSpan[age: EarthAge] -> List", "when an age of the Earth began and ended", Sourced, ground::span).cite(ICS)
        .ask(&["when (was|is|did) [the] {age} (period|era|epoch|eon|begin|start|end|)", "how long (did|was|ago was) [the] {age} (period|era|epoch|eon|) [last]", "{age} (period|era|epoch|eon|age|times)", "(dates|time|duration|start|beginning|end) of the {age} (period|era|epoch|eon|)"]).cards(&[("All ages", "GeologicTimeline[]")])
        .examples(&[("when was the jurassic", "{\"began\" -> \"201.4 ± 0.2 million years ago\", \"ended\" -> \"143.1 ± 0.6 million years ago\", \"lasted\" -> \"58.3 million years\", \"parts, the latest first\" -> \"Upper Jurassic, Middle Jurassic, Lower Jurassic\"}"), ("AgeSpan[\"Holocene\"]", "{\"began\" -> \"11,700 years ago\", \"goes on until\" -> \"today\", \"lasted\" -> \"11,700 years\", \"parts, the latest first\" -> \"Meghalayan, Northgrippian, Greenlandian\"}"), ("AgeSpan[\"Cambrian\"]", "{\"began\" -> \"538.8 ± 0.6 million years ago\", \"ended\" -> \"486.85 ± 1.5 million years ago\", \"lasted\" -> \"51.95 million years\", \"parts, the latest first\" -> \"Furongian, Miaolingian, Series 2, Terreneuvian\"}")]),
    Entry::run("EarthAt[time: LongAgo] -> List", "which age it was so many years ago, and what happened then", Sourced, ground::at).cite(ICS)
        .ask(&["what (happened|was|happened on earth) {time}", "(what|which|) (geological period|geologic period|period|age|era|geological age|epoch) (was it|was|is) {time}", "(earth|the earth|life on earth|life) {time}"]).cards(&[("All ages", "GeologicTimeline[]")])
        .examples(&[("what happened 66 million years ago", "{\"66 million years ago\" -> \"a great extinction: an asteroid strikes at Chicxulub in Mexico, and the dinosaurs die out, except the birds\", \"eon\" -> \"Phanerozoic\", \"era\" -> \"Mesozoic, then Cenozoic\", \"period\" -> \"Cretaceous, then Paleogene\", \"epoch\" -> \"Upper Cretaceous, then Paleocene\", \"age\" -> \"Maastrichtian, then Danian\"}"), ("EarthAt[100]", "{\"eon\" -> \"Phanerozoic\", \"era\" -> \"Mesozoic\", \"period\" -> \"Cretaceous\", \"epoch\" -> \"Upper Cretaceous\", \"age\" -> \"Cenomanian\"}"), ("EarthAt[5000]", "refused before the Earth")]),
    Entry::run("EarthEventTime[event: EarthEvent] -> Text", "when something happened in the past of the Earth", Sourced, ground::when).cite("The publication named with each event")
        .ask(&["when was the {event}", "when (did|was|were|is) [the] {event}", "when did [the] {event} (happen|end)", "how long ago (did|was|were) [the] {event} (happen|end|)", "(date|time) of [the] {event}"]).cards(&[("All ages", "GeologicTimeline[]")])
        .examples(&[("EarthEventTime[\"permian extinction\"]", "\"251.9 million years ago\""), ("when did the last ice age end", "\"11,700 years ago\"")]),
    Entry::run("GeologicTimeline[] -> Drawing", "the ages of the Earth in a picture", Sourced, ground::timeline).cite(ICS)
        .ask(&["(geologic|geological) (time scale|timescale|timeline|time|ages|periods|eras|time table)", "(timeline|history|ages|periods|eras) of the earth", "earth (timeline|history)", "list of (geological|geologic) (periods|eras|ages)"])
        .examples(&[("Head[GeologicTimeline[]]", "Drawing"), ("GeologicTimeline[][[1, 3]]", "{\"text\", {48., 17.2991}, \"Hadean\", \"ink\", 0}")]),
    Entry::run("AgeOfEarth[] -> Time", "how old the Earth is", Sourced, air::oldness).cite("G. B. Dalrymple, Geol. Soc. London Spec. Publ. 190 (2001), 205-221")
        .ask(&["how old is (the earth|earth|our planet|the planet earth|planet earth)", "age of [the] [planet] earth", "[the] earth age"])
        .examples(&[("how old is the earth", "Quantity[4540000000, \"yr\"]")]),
    // ---------- minerals ----------
    Entry::run("MineralHardness[mineral: Mineral] -> Any", "how hard a mineral is on the scale of Mohs", Sourced, stone::hardness).cite(STONES)
        .ask(&["hardness of {mineral}", "(hardness|mohs hardness) (of|) (a|an|) {mineral}", "how hard (is|are) (a|an|) {mineral}", "{mineral} (hardness|mohs hardness|mohs)"]).cards(&[("In short", "MineralData[mineral]"), ("The scale", "MohsScale[]")])
        .examples(&[("hardness of quartz", "7"), ("MineralHardness[\"Diamond\"]", "10"), ("MineralHardness[\"Talc\"]", "1"), ("MineralHardness[\"Lapis lazuli\"]", "\"5 to 6\"")]),
    Entry::run("MineralData[mineral: Mineral] -> List", "hardness, density, formula and crystals of a mineral", Sourced, stone::about).cite(STONES)
        .ask(&["(properties|data|facts) (of|about) [the mineral] {mineral}", "[the] mineral {mineral}", "{mineral} made of", "(crystal system|chemical formula) of {mineral}", "{mineral} (mineral|crystal system|properties)"])
        .examples(&[("MineralData[\"Quartz\"]", "{\"hardness by Mohs\" -> 7, \"density\" -> Quantity[53/20, \"g/cm^3\"], \"formula\" -> \"SiO₂\", \"crystals\" -> \"trigonal\"}"), ("MineralData[\"Gold\"]", "refused needs a mineral")]),
    Entry::run("MohsScale[] -> List", "the ten minerals of the scale of Mohs", Sourced, stone::scale).cite("F. Mohs, Grund-Riss der Mineralogie (1822)")
        .ask(&["(mohs scale|mohs hardness scale|mohs scale of hardness|mohs scale of mineral hardness|scale of mohs|mineral hardness scale|moh s scale)", "hardness scale of minerals"])
        .examples(&[("mohs scale", "{\"1\" -> \"Talc\", \"2\" -> \"Gypsum\", \"3\" -> \"Calcite\", \"4\" -> \"Fluorite\", \"5\" -> \"Apatite\", \"6\" -> \"Orthoclase\", \"7\" -> \"Quartz\", \"8\" -> \"Topaz\", \"9\" -> \"Corundum\", \"10\" -> \"Diamond\"}")]),
    Entry::run("Scratches[a: HardThing, b: HardThing] -> Truth", "whether one thing scratches another", Sourced, stone::scratches).cite(STONES)
        .ask(&["(can|does|will|would|do) {a} (scratch|cut) {b}", "is {a} harder than {b}"])
        .examples(&[("does diamond scratch glass", "True"), ("Scratches[\"Talc\", \"Glass\"]", "False"), ("Scratches[\"Quartz\", \"Amethyst\"]", "refused equally hard")]),
    Entry::run("HarderThing[a: HardThing, b: HardThing] -> Text", "which of two minerals or other things is the harder one", Sourced, stone::harder).cite(STONES)
        .ask(&["(which|what) is harder {a} or {b}", "harder {a} or {b}"])
        .examples(&[("what is harder, topaz or quartz", "\"Topaz\""), ("HarderThing[\"Fingernail\", \"Gypsum\"]", "\"Fingernail\""), ("HarderThing[\"Quartz\", \"Amethyst\"]", "refused equally hard")]),
    // ---------- climate ----------
    Entry::run("ClimateTable[place: GeoPlace] -> Any", "for each month of a town the mean, the highest and the lowest temperature of a day, and the rain", Sourced, air::table).cite(CLIMATE)
        .ask(&["(climate|climate data|climate table|average weather|typical weather|weather by month) (of|in|for) {place}", "{place} (climate|climate data|average weather|weather by month)", "[what is the] (average|mean|monthly) (temperature|temperatures) (in|of) {place} (by|per|each|for each) month", "(monthly temperatures|temperatures by month) (in|of) {place}"]).cards(&[("Temperature", "ClimateChart[place]"), ("Rain", "RainChart[place]")])
        .examples(&[("Head[ClimateTable[\"Rome\"]]", "Tabular"), ("ClimateTable[\"Rome\"][[1, 2, 4, 1]]", "39/5")]),
    Entry::run("ClimateChart[place: GeoPlace] -> Chart", "the temperatures of a town through the year", Sourced, air::chart).cite(CLIMATE).ask(&["(climate chart|climate graph|temperature chart|temperature graph|climograph) (of|for|in) {place}"])
        .examples(&[("Head[ClimateChart[\"Rome\"]]", "Chart"), ("ClimateChart[\"Rome\"][[1, 1, 1, 4, 1]]", "1")]),
    Entry::run("RainChart[place: GeoPlace] -> Chart", "the rain of a town through the year", Sourced, air::rain_chart).cite(CLIMATE).ask(&["(rain|rainfall|precipitation) (chart|graph|by month) (of|for|in) {place}"])
        .examples(&[("Head[RainChart[\"Rome\"]]", "Chart"), ("RainChart[\"Rome\"][[1, 1, 2, 4, 1]]", "64")]),
    Entry::run("MonthTemperature[place: GeoPlace, month: MonthNumber] -> Temperature", "the usual temperature of a town in a month", Sourced, air::warm).cite(CLIMATE).units(&["degC"])
        .ask(&["(average|mean|usual|typical|normal) (temperature|temp|temperatures) (in|of|for) {place} (in|during|for) {month}", "(average|mean|usual|typical|normal) {month} (temperature|temp|temperatures) (in|of|for) {place}", "[what is the] temperature (in|of) {place} in {month}", "how (warm|hot|cold) is [it in] {place} in {month}", "how (warm|hot|cold) is it in {month} in {place}", "[what is the] weather [like] in {place} in {month}", "{place} (temperature|weather|average temperature) in {month}"]).cards(&[("Through the year", "ClimateChart[place]")])
        .examples(&[("average temperature in rome in july", "Quantity[251/10, \"degC\"]"), ("MonthTemperature[\"Seattle\", 1]", "Quantity[57/10, \"degC\"]")]),
    Entry::run("TownTemperature[place: GeoPlace] -> Temperature", "the mean temperature of a town over the year", Sourced, air::warm_year).cite(CLIMATE).units(&["degC"])
        .ask(&["(average|mean|normal|usual|typical) (temperature|temp|temperatures) (in|of|for) {place} (per year|in a year|over the year|)", "(annual|yearly|average annual|average yearly|mean annual) (temperature|mean temperature) (in|of|for) {place}", "{place} (average|mean) temperature", "how (warm|hot|cold) is {place}"]).cards(&[("Through the year", "ClimateChart[place]")])
        .examples(&[("average temperature in rome", "Quantity[16, \"degC\"]"), ("TownTemperature[\"Phoenix, Arizona\"]", "Quantity[243/10, \"degC\"]")]),
    Entry::run("DayHigh[place: GeoPlace, month: MonthNumber] -> Temperature", "the usual highest temperature of a day in a month", Sourced, air::high).cite(CLIMATE).units(&["degC"])
        .ask(&["(average|mean|usual) (high|highest temperature|maximum temperature|daytime temperature|high temperature) (in|of) {place} in {month}"])
        .examples(&[("average high in chicago in july", "Quantity[148/5, \"degC\"]"), ("DayHigh[\"Rome\", 1]", "Quantity[59/5, \"degC\"]")]),
    Entry::run("NightLow[place: GeoPlace, month: MonthNumber] -> Temperature", "the usual lowest temperature of a night in a month", Sourced, air::low).cite(CLIMATE).units(&["degC"])
        .ask(&["(average|mean|usual) (low|lowest temperature|minimum temperature|night temperature|low temperature) (in|of) {place} in {month}"])
        .examples(&[("average low in chicago in january", "Quantity[-34/5, \"degC\"]"), ("NightLow[\"Rome\", 7]", "Quantity[98/5, \"degC\"]")]),
    Entry::run("TownRain[place: GeoPlace] -> Length", "rain and melted snow of a town in a year", Sourced, air::rain).cite(CLIMATE).units(&["mm"])
        .ask(&["rainfall in {place}", "(average|mean|annual|yearly|average annual|average yearly|) (rainfall|precipitation) (in|of|for) {place}", "how much (does it rain|rain falls|rain is there|precipitation falls|rain) (in|does) {place} (in a year|per year|a year|every year|get|have|)", "{place} (rainfall|precipitation|annual rainfall|average rainfall|annual precipitation)"]).cards(&[("Through the year", "RainChart[place]")])
        .examples(&[("rainfall in seattle", "Quantity[962, \"mm\"]"), ("TownRain[\"Cairo\"]", "Quantity[19, \"mm\"]")]),
    Entry::run("MonthRain[place: GeoPlace, month: MonthNumber] -> Length", "rain and melted snow of a town in a month", Sourced, air::rain_month).cite(CLIMATE).units(&["mm"])
        .ask(&["(average|) (rainfall|precipitation|rain) (in|of) {place} (in|during) {month}", "how much (does it rain|rain falls) in {place} in {month}", "{month} (rainfall|precipitation|rain) in {place}"]).cards(&[("Through the year", "RainChart[place]")])
        .examples(&[("MonthRain[\"Mumbai\", 7]", "Quantity[985, \"mm\"]"), ("rain in seattle in november", "Quantity[149, \"mm\"]")]),
    Entry::run("ExtremeMonth[place: GeoPlace, which: ClimateExtreme] -> List", "the warmest, coldest, wettest or driest month of a town", Sourced, air::extreme).cite(CLIMATE)
        .ask(&["(what|which) (is|) [the] {which} month (in|of) {place}", "{which} month (in|of) {place}", "{which} (time of year|time of the year|season) in {place}"]).cards(&[("Through the year", "ClimateChart[place]")])
        .examples(&[("wettest month in seattle", "{\"November\" -> Quantity[149, \"mm\"]}"), ("ExtremeMonth[\"Chicago\", \"warmest\"]", "{\"July\" -> Quantity[123/5, \"degC\"]}")]),
    Entry::run("KoeppenClass[place: GeoPlace] -> List", "the climate of a town by Köppen and Geiger", Sourced, air::class).cite("H. E. Beck et al., Scientific Data 5, 180214 (2018), table 2").cite(CLIMATE)
        .ask(&["climate type of {place}", "(koppen|köppen|koeppen|koppen geiger|köppen geiger) (climate|class|classification|climate classification|climate class) (of|for) {place}", "(climate zone|climate type|climate classification|type of climate|kind of climate) (of|in|for) {place}", "(what|which) (climate zone|climate type|type of climate|kind of climate|climate) (is|has|does) {place} (have|in|)"])
        .examples(&[("KoeppenClass[\"Singapore\"]", "{\"Af\" -> \"tropical, rain all year\"}"), ("KoeppenClass[\"Rome\"]", "{\"Csa\" -> \"mild winters, hot, dry summers\"}"), ("KoeppenClass[\"Cairo\"]", "{\"BWh\" -> \"hot desert\"}"), ("KoeppenClass[\"Chicago\"]", "{\"Dfa\" -> \"cold winters, hot summers, no dry season\"}")]),
    // ---------- the air ----------
    Entry::run("CarbonDioxide[year: YearNumber = DateObject[\"Today\"]] -> Any", "carbon dioxide in the air in parts per million", Sourced, air::co2).cite(GML).units(&["ppm"])
        .ask(&["co2 in {year}", "(co2|carbon dioxide|co2 level|co2 levels|co2 concentration|carbon dioxide level|carbon dioxide concentration|atmospheric co2) (in|of) [the year] {year}", "(co2|carbon dioxide|co2 level|co2 levels|co2 concentration|carbon dioxide level|atmospheric co2|current co2 level|current co2) (in the atmosphere|in the air|now|today|level|concentration)", "how much (co2|carbon dioxide) (is|was) [there] in the (air|atmosphere) [in] [{year}]"]).cards(&[("Since 1959", "CarbonDioxidePlot[]")])
        .examples(&[("co2 in 1980", "Quantity[8469/25, \"ppm\"]"), ("CarbonDioxide[2020]", "Quantity[41421/100, \"ppm\"]"), ("CarbonDioxide[1900]", "refused from 1959")]),
    Entry::run("CarbonDioxidePlot[] -> ListLinePlot", "carbon dioxide in the air since 1959", Sourced, air::co2_chart).cite(GML).ask(&["(keeling curve|co2 graph|co2 chart|graph of co2|plot of co2|co2 over time|co2 since 1959|history of co2)"])
        .examples(&[("Head[CarbonDioxidePlot[]]", "ListLinePlot"), ("CarbonDioxidePlot[][[1, 1]]", "{1959, 15799/50}")]),
    Entry::run("WarmingInYear[year: YearNumber = DateObject[\"Today\"]] -> Any", "how much warmer the Earth was in a year than from 1951 to 1980", Sourced, air::warming).cite(GISS).units(&["K"])
        .ask(&["(global temperature anomaly|temperature anomaly|global warming|global temperature|warming) (in|of) {year}", "how much (has the earth warmed|warmer is the earth|has the world warmed|has the planet warmed|has the climate warmed)", "(global warming|global temperature anomaly) (so far|today|now)"]).cards(&[("Since 1880", "WarmingPlot[]")])
        .examples(&[("WarmingInYear[2016]", "Quantity[101/100, \"K\"]"), ("WarmingInYear[1951]", "Quantity[-7/100, \"K\"]"), ("WarmingInYear[1700]", "refused from 1880")]),
    Entry::run("WarmingPlot[] -> ListLinePlot", "the temperature of the Earth since 1880", Sourced, air::warming_chart).cite(GISS).ask(&["(global warming|global temperature|global temperatures) (graph|chart|plot|over time|since 1880|history|curve)", "(graph|chart|plot) of (global warming|global temperature|global temperatures)"])
        .examples(&[("Head[WarmingPlot[]]", "ListLinePlot"), ("WarmingPlot[][[1, 1]]", "{1880, -17/100}")]),
    Entry::run("AirComposition[] -> List", "what the air is made of", Sourced, air::made_of).cite("U.S. Standard Atmosphere, 1976, table 3").cite(GML)
        .ask(&["(composition|make up|makeup|components|constituents|gases) (of|in) (air|the air|the atmosphere|earth s atmosphere|the earth s atmosphere|dry air|earths atmosphere)", "(air|the air|the atmosphere) made (of|up of)", "(what|which) gases are in (air|the air|the atmosphere)", "(percentage|percent|amount|share) of (oxygen|nitrogen|argon) in (air|the air|the atmosphere)", "(what|which|how many) (percent|percentage) of (air|the air|the atmosphere) is (oxygen|nitrogen|argon)", "how much (oxygen|nitrogen|argon) is in (air|the air|the atmosphere)", "air composition"])
        .examples(&[("composition of air", "{\"nitrogen\" -> Quantity[19521/250, \"%\"], \"oxygen\" -> Quantity[10473/500, \"%\"], \"argon\" -> Quantity[467/500, \"%\"], \"carbon dioxide\" -> Quantity[213/5000, \"%\"], \"neon\" -> Quantity[909/500000, \"%\"], \"helium\" -> Quantity[131/250000, \"%\"]}")]),
    Entry::run("AtmosphereLayers[] -> List", "the layers of the atmosphere from the ground up", Sourced, air::air_layers).cite("U.S. Standard Atmosphere, 1976")
        .ask(&["[the] (layers|parts|spheres) of the (atmosphere|air|earth s atmosphere)", "atmosphere layers", "atmospheric layers"])
        .examples(&[("Length[AtmosphereLayers[]]", "5"), ("AtmosphereLayers[][[1, 1]]", "\"troposphere\"")]),
    Entry::run("EarthLayers[] -> List", "the layers of the Earth from the crust to the core", Sourced, air::earth_layers).cite("A. M. Dziewonski, D. L. Anderson, Preliminary reference Earth model, Phys. Earth Planet. Inter. 25 (1981), 297-356")
        .ask(&["[the] (layers|structure|inner structure|interior) of [the] earth", "[the] earth s (layers|structure|interior)", "earth layers", "inside the earth", "(earth|the earth) made of"])
        .examples(&[("Length[EarthLayers[]]", "4"), ("EarthLayers[][[1, 1]]", "\"crust\"")]),
    // ---------- gravity and the compass ----------
    Entry::run("LocalGravity[place: GeoPlace] -> Acceleration", "the acceleration of gravity at a place", Machine, air::gravity).cite(WGS).units(&["m/s^2"])
        .ask(&["(gravity|gravitational acceleration|acceleration of gravity|acceleration due to gravity|g|local gravity) (in|at|on) {place}", "(gravity|gravitational acceleration) (on|at) [the] top of {place}", "how strong is gravity (in|at|on) {place}"])
        .examples(&[("gravity in mexico city", "Quantity[9779/1000, \"m/s^2\"]"), ("LocalGravity[\"Mount Everest\"]", "Quantity[2441/250, \"m/s^2\"]")]),
    Entry::run("GravityAtLatitude[latitude: GeoLatitude, height: Length = Quantity[0, \"m\"]] -> Acceleration", "the acceleration of gravity at a latitude and a height above the sea", Machine, air::gravity_at).cite(WGS).units(&["m/s^2"])
        .ask(&["(gravity|gravitational acceleration|acceleration of gravity|acceleration due to gravity) at (latitude|a latitude of|the|) {latitude}", "(gravity|gravitational acceleration|acceleration of gravity) at (latitude|a latitude of|the|) {latitude} (and|at) (a height of|an altitude of|) {height}"])
        .examples(&[("GravityAtLatitude[45]", "Quantity[49031/5000, \"m/s^2\"]"), ("GravityAtLatitude[90]", "Quantity[49161/5000, \"m/s^2\"]"), ("GravityAtLatitude[0]", "Quantity[97803/10000, \"m/s^2\"]"), ("GravityAtLatitude[45, Quantity[8848, \"m\"]]", "Quantity[9779/1000, \"m/s^2\"]")]),
    Entry::run("CompassDeclination[place: GeoPlace, when: YearNumber = DateObject[\"Today\"]] -> Angle", "how far a compass points away from true north", Machine, air::compass).cite(WMM).units(&["deg"])
        .ask(&["(magnetic declination|declination|compass declination|magnetic variation|compass variation|compass deviation) (in|of|at|for) {place}", "(magnetic declination|compass declination) (in|of|at|for) {place} in {when}", "{place} (magnetic declination|compass declination)"])
        .examples(&[("CompassDeclination[{-66, 17}, 2025]", "Quantity[-331/10, \"deg\"]"), ("CompassDeclination[\"Oslo\", 2040]", "refused 2040 is outside")]),
    Entry::planned("TideTimes[place: GeoPlace] -> List", "when it is high and low water; that needs constants of each harbour, and the offices that have them do not give them all away")
        .ask(&["(tide|tides|tide times|tide table|high tide|low tide) (in|at|for) {place}", "when is (high tide|low tide|high water|low water) (in|at) {place}"]),
]);
