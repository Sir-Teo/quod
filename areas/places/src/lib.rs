//! Places: states and provinces, their capitals and people; ZIP codes, area codes and counties; airports and their codes;
//! famous buildings, bridges, ships and aircraft; how many people speak a language.
//!
//! Typical questions: capital of texas | population of bavaria | zip code 94110 | area code 212 | airport code of lisbon |
//! how tall is the eiffel tower | tallest building in the world | when did the titanic sink | how many people speak swahili
//! Truth: US Census Bureau, Wikidata, OurAirports, Unicode CLDR and libphonenumber, each named with its answer; heights of buildings
//! compared with a second source; the capitals and the borders of the states of the US against what every atlas has
//! Traps: Georgia and New York are two things each; IN and OR are words; a height is with the antenna or without; a town ends at its
//! border and not where the houses end; a ZIP code is a way of a postman and no area; lists of the tallest go out of date
//! Later: Postcodes of other countries, outlines of the regions of Europe and Asia, street addresses, seaports and stations
//!
//! Countries belong to `quod-facts` and `society`, mountains, rivers and distances to `maps`.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Machine, Sourced}, Entry};
mod airports;
mod base;
mod regions;
mod things;
mod tongues;
mod us;

const WIKI: &str = "Wikidata, 2026-12-25; US Census Bureau, estimates of July 2025";
const CENSUS: &str = "US Census Bureau, estimates of July 2025, Gazetteer of 2025, ZIP Code Tabulation Areas of 2020";
const PLANES: &str = "OurAirports, open data, 2026-12-25";
const PHONES: &str = "libphonenumber, geocoding of +1";
const THINGS: &str = "Wikidata, 2026-12-25, compared with the English Wikipedia where it was in doubt";
const CLDR: &str = "Unicode CLDR 49, territory information";
const EARTH: &str = "Natural Earth 5.2, 1:50 million";

pub const AREA: Area = Area::new("places", "States, airports and famous buildings", &[
    // ---------- kinds ----------
    Entry::kind("Region", "a state, a province or a region of a country", regions::is_region).read(regions::read_region).only("^^").names(regions::names).samples(&[("texas", "\"Texas, United States\""), ("the state of georgia", "\"Georgia, United States\""), ("bavaria", "\"Bavaria, Germany\"")]),
    Entry::kind("NamedRegion", "a state, a province or a region, asked for something that towns do not have", regions::is_region).read(regions::read_named).only("^^").names(regions::names).samples(&[("washington", "\"Washington, United States\"")]),
    Entry::kind("RegionAlone", "a state, a province or a region whose name stands alone", |e| base::is_told(e, "RegionCard", &["what"]) && !things::is_card(e)).read(regions::read_alone).only("^^").names(regions::names).said(base::said_told).short(base::said_told).cards(&[("On the map", "RegionMap[Last[First[#]]]"), ("Largest towns", "LargestTowns[Last[First[#]]]")]).samples(&[("texas", "RegionCard[\"Texas, United States\"]"), ("TX", "RegionCard[\"Texas, United States\"]")]),
    Entry::kind("USState", "a state of the United States", regions::is_state).read(regions::read_state).only("^^").names(regions::names).samples(&[("ohio", "\"Ohio, United States\""), ("georgia", "\"Georgia, United States\"")]),
    Entry::kind("RegionLand", "a country whose states, provinces or regions are known here", regions::is_land).read(regions::read_land).samples(&[("germany", "\"Germany\""), ("us", "\"United States\"")]),
    Entry::kind("RegionOrder", "by area or by population", regions::is_by).samples(&[("", "\"area\"")]),
    Entry::kind("RegionEnd", "largest or smallest", regions::is_end).samples(&[("", "\"largest\"")]),
    Entry::kind("RegionList", "the largest, smallest or most populated states or regions", regions::is_top).read(regions::read_top).only("largest|biggest|highest|smallest|lowest|populat|populous|inhabitants|people").said(regions::said_top).short(regions::said_top).cards(&[("The first one", "RegionCard[First[First[#]]]")]).samples(&[("largest state in the us", "TopRegions[\"United States\", \"area\", 1, 1, \"largest\"]")]),
    Entry::kind("USTown", "a town in the United States", us::is_town).read(us::read_town).samples(&[("austin", "\"austin\""), ("portland, maine", "\"portland, maine\"")]),
    Entry::kind("USCounty", "a county of the United States", us::is_county).read(us::read_county).only("county|parish").cards(&[("In short", "CountyFacts[#]")]).samples(&[("cook county", "\"cook county\""), ("orange county, california", "\"orange county, california\"")]),
    Entry::kind("ZipCode", "a ZIP code with five digits", us::is_zip).read(us::read_zip).samples(&[("94110", "\"94110\"")]),
    Entry::kind("AreaCode", "an area code with three digits", us::is_phone).read(us::read_phone).samples(&[("212", "\"212\"")]),
    Entry::kind("AirportAlone", "an airport whose name or code stands alone", |e| base::is_told(e, "AirportFacts", &["code"])).read(airports::read_alone).only("airport|^^^").names(airports::names).said(base::said_told).short(base::said_told).cards(&[("On the map", "GeoGraphics[Last[#[[-1]]]]")]).samples(&[("LHR", "AirportFacts[\"LHR airport\"]"), ("heathrow airport", "AirportFacts[\"heathrow airport\"]")]),
    Entry::kind("AirportEnd", "an airport by its code, its name or its town, where nothing else can stand", airports::is).read(airports::read_end).samples(&[("HNL", "\"HNL airport\"")]),
    Entry::kind("AirportPlace", "a town or a country", airports::is_place).read(airports::read_place).samples(&[("lisbon", "\"lisbon\""), ("portugal", "\"portugal\"")]),
    Entry::kind("FlightTown", "a town, for the airport that serves it", airports::is_town).read(airports::read_town).samples(&[("san francisco", "\"san francisco\"")]),
    Entry::kind("Landmark", "a famous building, bridge, dam, tunnel, ship or aircraft", |e| things::is(e, things::ALL)).read(|t| things::read(t, things::ALL)).names(things::every).samples(&[("eiffel tower", "\"Eiffel Tower\""), ("the titanic", "\"Titanic\"")]),
    Entry::kind("LandmarkAlone", "a famous building, bridge, dam, tunnel, ship or aircraft whose name stands alone", things::is_card).read(things::read_alone).names(things::every).said(base::said_told).short(base::said_told).samples(&[("eiffel tower", "LandmarkCard[\"Eiffel Tower\"]")]).cards(&[("Its country on the map", "GeoGraphics[Last[#[[3]]]]")]),
    Entry::kind("HighThing", "a building, a tower, a statue, a bridge, a dam or an aircraft", |e| things::is(e, things::HIGH)).read(|t| things::read(t, things::HIGH)).names(things::every).samples(&[("eiffel tower", "\"Eiffel Tower\"")]),
    Entry::kind("LongThing", "a bridge, a dam, a tunnel, a canal, a ship or an aircraft", |e| things::is(e, things::LONG)).read(|t| things::read(t, things::LONG)).names(things::every).samples(&[("golden gate bridge", "\"Golden Gate Bridge\"")]),
    Entry::kind("Bridge", "a bridge", |e| things::is(e, "r")).read(|t| things::read(t, "r")).names(things::every).samples(&[("brooklyn bridge", "\"Brooklyn Bridge\"")]),
    Entry::kind("Skyscraper", "a building with floors", |e| things::is(e, things::FLOORS)).read(|t| things::read(t, things::FLOORS)).names(things::every).samples(&[("burj khalifa", "\"Burj Khalifa\"")]),
    Entry::kind("FixedLandmark", "a building, a bridge, a dam, a tunnel or a canal", |e| things::is(e, things::FIXED)).read(|t| things::read(t, things::FIXED)).names(things::every).samples(&[("hoover dam", "\"Hoover Dam\"")]),
    Entry::kind("Ship", "a famous ship", |e| things::is(e, things::SHIPS)).read(|t| things::read(t, things::SHIPS)).names(things::every).samples(&[("titanic", "\"Titanic\"")]),
    Entry::kind("Aircraft", "a type of aircraft", |e| things::is(e, things::PLANES)).read(|t| things::read(t, things::PLANES)).names(things::every).samples(&[("boeing 747", "\"Boeing 747\"")]),
    Entry::kind("LandmarkSort", "building, tower, statue, bridge, dam, tunnel or canal", things::is_sort).read(things::read_sort).samples(&[("bridges", "\"bridge\"")]),
    Entry::kind("LandmarkOrder", "by height, length or span", things::is_by).samples(&[("", "\"height\"")]),
    Entry::kind("LandmarkList", "the tallest buildings, longest bridges and so on", things::is_top).read(things::read_top).only("tallest|highest|biggest|largest|longest|suspension").said(things::said_top).short(things::said_top).cards(&[("The first one", "LandmarkCard[First[First[#]]]")]).samples(&[("tallest building in asia", "TopThings[\"building\", \"asia\", 1, 1, \"height\"]")]),
    Entry::kind("SpokenLanguage", "a language that people speak", tongues::is).read(tongues::read).samples(&[("swahili", "\"swahili\"")]),
    // ---------- states and regions ----------
    Entry::run("RegionCapital[region: NamedRegion] -> Text", "the capital of a state, a province or a region", Sourced, regions::capital).cite(WIKI)
        .ask(&["[name] (capital|capital city|state capital) of {region}", "{region} (capital|capital city|state capital)", "(capital|state capital) {region}", "(what|which) (city|town) is the capital of {region}"]).cards(&[("In short", "RegionCard[region]")])
        .examples(&[("capital of texas", "\"Austin\""), ("what is the capital of new york state", "\"Albany\""), ("capital of bavaria", "\"Munich\""), ("capital NY", "\"Albany\""), ("capital of the province of british columbia", "\"Victoria\""), ("RegionCapital[\"Eastern Cape\"]", "\"Bhisho\""), ("RegionCapital[\"District of Columbia\"]", "refused is no state")]),
    Entry::run("IsRegionCapital[town: Words, region: NamedRegion] -> Truth", "is a town the capital of a state, a province or a region", Sourced, regions::is_capital).cite(WIKI)
        .ask(&["is {town} the (capital|capital city|state capital) of {region}"]).cards(&[("In short", "RegionCard[region]")])
        .examples(&[("is houston the capital of texas", "False"), ("is saint paul the capital of minnesota", "True"), ("IsRegionCapital[\"Edinburgh\", \"Scotland\"]", "True"), ("IsRegionCapital[\"München\", \"Bavaria\"]", "refused has Munich")]),
    Entry::run("RegionPopulation[region: Region] -> Integer", "how many people live in a state, a province or a region", Sourced, regions::population).cite(WIKI)
        .ask(&["(population|inhabitants|number of people|number of inhabitants) (of|in) {region}", "{region} population", "how many (people|inhabitants|folks) (live in|are in|are there in|has) {region}", "how many (people|inhabitants) does {region} have", "how populous is {region}", "people (in|living in) {region}"]).cards(&[("In short", "RegionCard[region]"), ("People for each km²", "RegionDensity[region]")])
        .examples(&[("population of texas", "31709821"), ("RegionPopulation[\"Ontario\"]", "14223942"), ("RegionPopulation[\"Chandigarh\"]", "refused no population of")]),
    Entry::run("RegionArea[region: Region] -> Quantity", "how large a state, a province or a region is", Sourced, regions::area).cite(WIKI)
        .ask(&["(area|size|surface area) of {region}", "{region} (area|size)", "how (big|large) is {region}", "how many (square miles|square kilometers|square kilometres|sq mi|sq km) is {region}"]).cards(&[("In short", "RegionCard[region]"), ("On the map", "RegionMap[region]")])
        .examples(&[("how big is alaska", "Quantity[1724219, \"km^2\"]"), ("RegionArea[\"Bavaria\"]", "Quantity[70551, \"km^2\"]"), ("area of florida", "Quantity[184934, \"km^2\"]"), ("RegionArea[\"Uppsala\"]", "refused no area of")]),
    Entry::run("RegionDensity[region: Region] -> Any", "how many people there are for each square kilometre of a state or a region", Sourced, regions::density).cite(WIKI)
        .ask(&["population density (of|in) {region}", "{region} population density", "how densely populated is {region}"])
        .examples(&[("population density of new jersey", "Quantity[2506/5, \"1/km^2\"]")]),
    Entry::run("RegionCountry[region: Region] -> Text", "the country that a state, a province or a region belongs to", Sourced, regions::country_of).cite(WIKI)
        .ask(&["(what|which) country is {region} in", "in (what|which) country is {region}", "(what|which) country does {region} belong to", "country of {region}", "where is {region}"]).cards(&[("On the map", "RegionMap[region]"), ("In short", "RegionCard[region]")])
        .examples(&[("what country is bavaria in", "\"Germany\""), ("RegionCountry[\"Hokkaido\"]", "\"Japan\"")]),
    Entry::run("RegionNeighbours[region: NamedRegion] -> List", "the states or provinces that have a border with one", Sourced, regions::neighbours).cite(EARTH)
        .ask(&["(states|provinces|what states|which states|what provinces|which provinces) (that border|bordering|border|next to|around|neighboring|neighbouring|surround|surrounding|touch) {region}", "(neighbours|neighbors|neighboring states|neighbouring states|bordering states) of {region}", "{region} (neighbours|neighbors|borders|bordering states|neighboring states)", "(what|which) (states|provinces) does {region} border"]).cards(&[("On the map", "RegionMap[region]")])
        .examples(&[("what states border texas", "{\"Arkansas\", \"Louisiana\", \"New Mexico\", \"Oklahoma\"}"), ("RegionNeighbours[\"Hawaii\"]", "{}"), ("RegionNeighbours[\"Alberta\"]", "{\"British Columbia\", \"Northwest Territories\", \"Saskatchewan\"}"), ("RegionNeighbours[\"Bavaria\"]", "refused not here yet")]),
    Entry::run("RegionsTouch[a: NamedRegion, b: NamedRegion] -> Truth", "do two states or provinces have a border with each other", Sourced, regions::touch).cite(EARTH)
        .ask(&["(does|do) {a} (border|touch) {b}", "is {a} (next to|beside|bordering) {b}", "(does|do) {a} and {b} (share a border|border|touch|border each other|touch each other)", "(does|do) {a} (have|share) a border with {b}"]).cards(&[("The neighbours of the first", "RegionNeighbours[a]")])
        .examples(&[("is nevada next to california", "True"), ("does ohio border texas", "False"), ("RegionsTouch[\"Bavaria\", \"Hesse\"]", "refused not here yet")]),
    Entry::run("RegionCard[region: Region] -> List", "what is known here about a state, a province or a region", Sourced, regions::card).cite(WIKI)
        .ask(&["(facts about|about|facts on|tell me about|information about) {region}", "{region} (facts|state)", "is {region} a (state|province)", "(what|which) (state|province) is {region}", "(what|which) state (does|has) [the] [(abbreviation|letters)] {region} [(stand for|mean)]"]).cards(&[("On the map", "RegionMap[region]")])
        .examples(&[("what state is TX", "{\"name\" -> \"Texas\", \"what\" -> \"state of the United States\", \"short\" -> \"TX\", \"capital\" -> \"Austin\", \"largest town\" -> \"Houston\", \"population\" -> 31709821, \"area\" -> Quantity[695668, \"km^2\"], \"joined the United States\" -> \"29 December 1845\"}"), ("RegionCard[\"Geneva, Switzerland\"][[2]]", "\"what\" -> \"canton of Switzerland\"")]),
    Entry::run("StateAbbreviation[state: USState] -> Text", "the two letters of a state of the United States", Sourced, regions::short).cite(CENSUS)
        .ask(&["(abbreviation|short form|postal abbreviation|postal code letters|two letter code|state code|initials) (of|for) {state}", "{state} (abbreviation|postal abbreviation|state code)", "how (do you|to|do i) abbreviate {state}"])
        .examples(&[("abbreviation for missouri", "\"MO\""), ("StateAbbreviation[\"Maine\"]", "\"ME\"")]),
    Entry::run("StateJoined[state: USState] -> Text", "the day on which a state joined the United States", Sourced, regions::joined).cite(WIKI)
        .ask(&["when did {state} (become a state|join the union|join the united states|join the us|enter the union)", "when was {state} (admitted|admitted to the union|founded as a state)", "(year|date) {state} (became a state|joined the union)", "statehood of {state}", "{state} statehood"])
        .examples(&[("when did hawaii become a state", "\"21 August 1959\""), ("StateJoined[\"Delaware\"]", "\"7 December 1787\""), ("StateJoined[\"DC\"]", "refused is no state")]),
    Entry::run("RegionNames[country: RegionLand = \"United States\"] -> List", "the states, provinces, cantons or regions of a country", Sourced, regions::list).cite(WIKI)
        .ask(&["[(list|names|all)] [of] [(all|the)] (states or regions|states|provinces|regions|cantons|prefectures|counties|voivodeships|governorates|territories|autonomous communities|federal states) (of|in) {country}", "{country} (states|provinces|cantons|prefectures|voivodeships|governorates|autonomous communities|federal states)", "(what|which) are the (states|provinces|regions|cantons|prefectures) (of|in) {country}", "[(what are|name|list)] the (50|fifty) [us] states"]).cards(&[("On the map", "RegionsMap[country]"), ("Capitals", "RegionCapitals[country]")])
        .examples(&[("provinces of canada", "{\"Alberta\", \"British Columbia\", \"Manitoba\", \"New Brunswick\", \"Newfoundland and Labrador\", \"Northwest Territories\", \"Nova Scotia\", \"Nunavut\", \"Ontario\", \"Prince Edward Island\", \"Quebec\", \"Saskatchewan\", \"Yukon\"}"), ("Length[RegionNames[\"us\"]]", "50"), ("RegionNames[\"united kingdom\"]", "{\"England\", \"Northern Ireland\", \"Scotland\", \"Wales\"}"), ("RegionNames[\"Narnia\"]", "refused needs a country")]),
    Entry::run("RegionCount[country: RegionLand = \"United States\"] -> Integer", "how many states, provinces or regions a country has", Sourced, regions::how_many).cite(WIKI)
        .ask(&["how many (states or regions|states|provinces|regions|cantons|prefectures|counties|voivodeships|governorates|autonomous communities|federal states) (are in|are there in|in) {country}", "how many (states or regions|states|provinces|regions|cantons|prefectures|counties|voivodeships|governorates|autonomous communities|federal states) (does|do|has) {country} [have]", "number of (states|provinces|regions|cantons|prefectures|governorates|voivodeships) (of|in) {country}", "how many {country} (states|provinces|cantons|prefectures)", "how many (us states|states) are there"])
        .examples(&[("how many states are in the us", "50"), ("how many cantons does switzerland have", "26"), ("RegionCount[\"canada\"]", "10")]),
    Entry::run("RegionCapitals[country: RegionLand] -> List", "the capitals of all states, provinces or regions of a country", Sourced, regions::capitals).cite(WIKI)
        .ask(&["[(list of|all|the|list)] (state capitals|capitals|capital cities) of [(all|the)] {country} (states|provinces|cantons|regions|prefectures)", "[(list of|all|the|list)] (state capitals|provincial capitals) (of|in) {country}", "{country} (state capitals|states and capitals|provinces and capitals)", "(states and capitals|states and their capitals|provinces and capitals) of {country}"])
        .examples(&[("state capitals of australia", "{\"Australian Capital Territory\" -> \"Canberra\", \"New South Wales\" -> \"Sydney\", \"Northern Territory\" -> \"Darwin\", \"Queensland\" -> \"Brisbane\", \"South Australia\" -> \"Adelaide\", \"Tasmania\" -> \"Hobart\", \"Victoria\" -> \"Melbourne\", \"Western Australia\" -> \"Perth\"}")]),
    Entry::run("TopRegions[country: RegionLand, by: RegionOrder = \"area\", count: Integer = 10, from: Integer = 1, end: RegionEnd = \"largest\"] -> List", "the largest, smallest, most or least populated states or regions of a country", Sourced, regions::top).cite(WIKI)
        .examples(&[("largest state in the us", "{\"Alaska\" -> Quantity[1724219, \"km^2\"]}"), ("3 most populated us states", "{\"California\" -> 39355309, \"Texas\" -> 31709821, \"Florida\" -> 23462518}"), ("smallest canton of switzerland", "{\"Basel-Stadt\" -> Quantity[37, \"km^2\"]}"), ("TopRegions[\"canada\", \"area\", 1]", "{\"Nunavut\" -> Quantity[2038722, \"km^2\"]}"), ("TopRegions[\"Sweden\", \"area\"]", "refused are not here"), ("second largest state in the us", "{\"Texas\" -> Quantity[695668, \"km^2\"]}")]),
    Entry::run("RegionMap[region: Region] -> Drawing", "a map of a country with one state or province marked", Sourced, regions::map).cite(EARTH)
        .ask(&["(map|location) of {region}", "{region} (map|on a map|on the map)", "(show|draw) [me] {region} [on (a|the) map]", "where in (the us|the usa|the united states|america|canada|australia|brazil) is {region}"]).cards(&[("In short", "RegionCard[region]")])
        .examples(&[("Head[RegionMap[\"Texas\"]]", "Drawing"), ("First[Select[First[RegionMap[\"Alberta\"]], First[#] == \"text\" &]]", "{\"text\", {-1147, -403}, \"Alberta\", \"ink\", 0}"), ("RegionMap[\"Bavaria\"]", "refused no map of the regions of Germany")]),
    Entry::run("RegionsMap[country: RegionLand] -> Drawing", "a map with the states or provinces of a country", Sourced, regions::map_of).cite(EARTH)
        .ask(&["map of [(the|all)] (states|provinces) (of|in) {country}", "map of [(the|all)] {country} (states|provinces)", "map of {country} with (states|provinces)"])
        .examples(&[("Head[RegionsMap[\"us\"]]", "Drawing"), ("First[Select[First[RegionsMap[\"canada\"]], First[#] == \"text\" &]]", "{\"text\", {1547, -460}, \"Quebec\", \"ink\", 0}"), ("RegionsMap[\"italy\"]", "refused no map of the regions of Italy")]),
    // ---------- towns, counties, codes ----------
    Entry::run("LargestTown[state: USState] -> Text", "the largest town of a state of the United States", Sourced, us::largest).cite(CENSUS)
        .ask(&["(largest|biggest|most populated|most populous) (city|town) (in|of) {state}", "(what|which) is the (largest|biggest) (city|town) in {state}"]).cards(&[("The next ones", "LargestTowns[state]")])
        .examples(&[("largest city in texas", "\"Houston\""), ("LargestTown[\"Vermont\"]", "\"Burlington\"")]),
    Entry::run("LargestTowns[state: USState, count: Integer = 10] -> List", "the largest towns of a state of the United States with their people", Sourced, us::towns_of).cite(CENSUS)
        .ask(&["[{count}] (largest|biggest|main|major|) (cities|towns) (in|of) {state}", "[{count}] (largest|biggest|main|major) {state} cities", "list of (cities|towns) in {state}"])
        .examples(&[("3 largest cities in california", "{\"Los Angeles\" -> 3869089, \"San Diego\" -> 1406106, \"San Jose\" -> 989814}"), ("LargestTowns[\"Ohio\", 0]", "refused 1 to 100")]),
    Entry::run("CountyNames[state: USState] -> List", "the counties of a state of the United States", Sourced, us::counties).cite(CENSUS)
        .ask(&["[(list of|all|the|list)] (counties|parishes) (of|in) {state}", "{state} counties"])
        .examples(&[("counties in delaware", "{\"Kent County\", \"New Castle County\", \"Sussex County\"}"), ("Length[CountyNames[\"Texas\"]]", "254")]),
    Entry::run("CountyCount[state: USState] -> Integer", "how many counties a state of the United States has", Sourced, us::county_count).cite(CENSUS)
        .ask(&["how many (counties|parishes) (are in|are there in|in) {state}", "how many (counties|parishes) (does|has) {state} [have]", "number of (counties|parishes) in {state}"])
        .examples(&[("how many counties are in texas", "254"), ("how many counties does georgia have", "159"), ("CountyCount[\"Virginia\"]", "95")]),
    Entry::run("TownState[town: USTown] -> Text", "the state of a town in the United States", Sourced, us::town_state).cite(CENSUS)
        .ask(&["(what|which) state is {town} in", "in (what|which) state is {town}", "(what|which) (us|u.s.|american) state is {town} in"]).cards(&[("The county", "TownCounty[town]")])
        .examples(&[("which state is Chicago in", "\"Illinois\""), ("TownState[\"Portland, Maine\"]", "\"Maine\""), ("TownState[\"Xyzzy\"]", "refused no town of the name")]),
    Entry::run("TownCounty[town: USTown] -> Any", "the county of a town in the United States", Sourced, us::town_county).cite(CENSUS)
        .ask(&["(what|which) county is {town} in", "in (what|which) county is {town}", "county of {town}", "(what|which) county does {town} belong to", "{town} county name"])
        .examples(&[("what county is austin in", "{\"Travis County\", \"Williamson County\", \"Hays County\"}"), ("what county is san francisco in", "\"San Francisco County\""), ("TownCounty[\"Xyzzy\"]", "refused no town of the name")]),
    Entry::run("CountyFacts[county: USCounty] -> List", "people and area of a county of the United States", Sourced, us::county).cite(CENSUS)
        .ask(&["(population|size|area|facts about|about|people in|population in) (of|) {county}", "{county} (population|area|facts)", "how many people live in {county}", "how (big|large) is {county}"])
        .examples(&[("population of cook county", "{\"name\" -> \"Cook County\", \"state\" -> \"Illinois\", \"population\" -> 5194625, \"area\" -> Quantity[4234, \"km^2\"]}"), ("CountyFacts[\"xyzzy county\"]", "refused no county")]),
    Entry::run("ZipPlace[code: ZipCode] -> List", "the town, the county and the state of a ZIP code of the United States", Sourced, us::zip).cite(CENSUS).revision(2)
        .ask(&["(zip code|zip|zipcode|postal code|us zip code) [(for|of)] {code}", "{code} (zip|zip code|zipcode|postal code)", "(what|which) (city|town|place|state) (is|has) (zip|zip code|zipcode) {code}", "where is (zip|zip code|zipcode) {code}", "(what|which) (city|town|state) is {code} [zip code]", "(what|which) (city|town|place|state|county) is (zip|zip code|zipcode) {code} in", "in (what|which) (city|town|state|county) is (zip|zip code|zipcode) {code}"])
        .examples(&[("zip code 94110", "{\"town\" -> \"San Francisco\", \"county\" -> \"San Francisco\", \"state\" -> \"California\"}"), ("where is zip code 10001", "{\"town\" -> \"New York\", \"county\" -> \"New York\", \"state\" -> \"New York\"}"), ("zip code 90210", "{\"towns\" -> {\"Los Angeles\", \"Beverly Hills\"}, \"county\" -> \"Los Angeles\", \"state\" -> \"California\"}"), ("which state is zip code 60614 in", "{\"town\" -> \"Chicago\", \"county\" -> \"Cook\", \"state\" -> \"Illinois\"}"), ("ZipPlace[\"59001\"]", "{\"partly in\" -> {\"Absarokee\"}, \"county\" -> \"Stillwater\", \"state\" -> \"Montana\"}"), ("zip code 00000", "refused no area for the ZIP code")]),
    Entry::run("TownZips[town: USTown] -> List", "the ZIP codes of a town in the United States", Sourced, us::zips_of).cite(CENSUS).revision(2)
        .ask(&["(zip codes|zip|zip code|zipcode|zipcodes|postal code|postal codes) (of|for|in|) {town}", "{town} (zip|zip code|zip codes|zipcode|zipcodes)", "what (is the|are the) (zip code|zip codes|zipcode) (of|for|in) {town}"])
        .examples(&[("zip codes of cambridge massachusetts", "{\"02138\", \"02139\", \"02140\", \"02141\", \"02142\"}"), ("zip codes of beverly hills", "{\"90210\", \"90211\", \"90212\"}"), ("zip code Aspen CO", "{\"81611\"}"), ("TownZips[\"Xyzzy\"]", "refused no town of the name")]),
    Entry::run("AreaCodePlace[code: AreaCode] -> Text", "where telephone numbers with an area code of North America belong", Sourced, us::phone).cite(PHONES).revision(2)
        .ask(&["area code [(for|of)] {code}", "{code} area code", "where is [area code] {code} area code", "where is area code {code}", "(what|which) (city|state|place|town) (is|has) area code {code}", "where is a {code} number from", "phone numbers with {code}"])
        .examples(&[("area code 212", "\"New York, New York\""), ("where is area code 907", "\"Alaska\""), ("AreaCodePlace[\"800\"]", "refused free for the caller"), ("AreaCodePlace[\"299\"]", "refused no area code 299")]),
    Entry::run("AreaCodes[place: AirportPlace] -> Any", "the telephone area codes of a town or a state in North America", Sourced, us::phones_of).cite(PHONES).revision(2)
        .ask(&["(area code|area codes|phone area code|dialing code|telephone area code) (of|for|in) {place}", "{place} (area code|area codes)", "what (is the|are the) area (code|codes) (of|for|in) {place}", "(what|which) area (code|codes) (does|has) {place} [have]"])
        .examples(&[("area code of chicago", "{\"312\", \"773\", \"872\"}"), ("area code of Houston", "{\"281\", \"346\", \"621\", \"713\", \"832\"}"), ("area code for alaska", "{\"907\"}"), ("AreaCodes[\"Xyzzy\"]", "refused no town")]),
    // ---------- airports ----------
    Entry::run("AirportFacts[airport: AirportEnd] -> List", "name, codes and place of an airport", Sourced, airports::facts).cite(PLANES)
        .ask(&["(airport|airport code|iata code|iata) {airport}", "{airport} (iata code|airport code|code|iata|location)", "(what|which) airport (is|has the code) {airport}", "where is {airport}", "(what|which) (airport code|iata code) is {airport}", "(name|place) of {airport}"])
        .examples(&[("what airport is LHR", "{\"name\" -> \"London Heathrow Airport\", \"code\" -> \"LHR\", \"code of pilots (ICAO)\" -> \"EGLL\", \"place\" -> \"London, United Kingdom\", \"height above the sea\" -> Quantity[25, \"m\"], \"position\" -> GeoPosition[{514707/10000, -4599/10000}]}"), ("AirportFacts[\"QQQ airport\"]", "refused no airport QQQ")]),
    Entry::run("AirportHeight[airport: AirportEnd] -> Length", "how high an airport lies above the sea", Sourced, airports::height).cite(PLANES)
        .ask(&["(elevation|altitude|height|height above sea level) of {airport}", "{airport} (elevation|altitude|height)", "how high is {airport} [above sea level]"])
        .examples(&[("elevation of Denver airport", "Quantity[1655, \"m\"]"), ("AirportHeight[\"LHR airport\"] / Quantity[1, \"m\"]", "25"), ("AirportHeight[\"QQQ airport\"]", "refused no airport QQQ")]),
    Entry::run("AirportCountry[airport: AirportEnd] -> Text", "the country in which an airport is", Sourced, airports::country_of).cite(PLANES)
        .ask(&["(what|which) country is [the] [(airport code|airport|code)] {airport} in", "in (what|which) country is [the] [(airport code|airport|code)] {airport}", "country of [the] [airport] [code] {airport}"]).cards(&[("In short", "AirportFacts[airport]")])
        .examples(&[("what country is the airport code CDG in", "\"France\""), ("AirportCountry[\"BSL\"]", "\"France\""), ("AirportCountry[7]", "refused needs"), ("AirportCountry[\"GVA airport\"]", "\"Switzerland\"")]),
    Entry::run("AirportCode[place: AirportPlace] -> Any", "the codes of the airports of a town", Sourced, airports::codes).cite(PLANES)
        .ask(&["(airport code|airport codes|iata code|iata codes|code of the airport|code for the airport|airport abbreviation) (of|for|in) {place} [airport]", "{place} (airport code|airport codes|iata code|iata codes)", "what is the (airport code|iata code) (of|for|in) {place} [airport]"])
        .examples(&[("airport code of lisbon", "\"LIS\""), ("airport code for munich", "\"MUC\""), ("AirportCode[\"Milan\"]", "{\"Il Caravaggio International Airport\" -> \"BGY\", \"Milano Linate Airport\" -> \"LIN\", \"Milan Malpensa International Airport\" -> \"MXP\"}"), ("AirportCode[\"Xyzzy\"]", "refused no airport")]),
    Entry::run("AirportsIn[place: AirportPlace] -> List", "the airports of a country or a town that have flights by timetable", Sourced, airports::inside).cite(PLANES)
        .ask(&["[(list of|all|the|main|major|international|largest)] airports (in|of|near) {place}", "{place} airports", "(what|which) airports (are in|are there in|does) {place} [have]", "(what|which) airport (is in|is there in|serves) {place}"])
        .examples(&[("airports in tokyo", "{\"HND\" -> \"Tokyo Haneda International Airport\", \"NRT\" -> \"Narita International Airport, Tokyo\"}"), ("Head[AirportsIn[\"portugal\"]]", "List"), ("AirportsIn[\"Xyzzy\"]", "refused no airport in Xyzzy")]),
    Entry::run("AirportDistance[from: AirportEnd, to: AirportEnd] -> Length", "how far it is from one airport to another", Sourced, airports::distance).worked_out().cite(PLANES)
        .ask(&["(distance|flight distance|air distance|air miles) (from|between) {from} (to|and) {to}", "how far is [it from] {from} (to|from) {to}", "{from} to {to} (distance|miles|km)", "(distance|flight distance) {from} (to|and) {to}", "how far is [it] (by plane|by air) from {from} to {to}"])
        .examples(&[("distance from JFK to LHR", "Quantity[5555, \"km\"]"), ("AirportDistance[\"LHR airport\", \"heathrow airport\"]", "refused the same airport")]),
    Entry::run("AirportDistance[from: FlightTown, to: AirportEnd] -> Length", "how far it is from the airport of a town to another airport", Sourced, airports::distance).worked_out().cite(PLANES)
        .ask(&["(flight distance|air distance|air miles) (from|between) {from} (to|and) {to}", "how far is [it] (by plane|by air) from {from} to {to}", "(distance|how far is it) from {from} to {to}"])
        .examples(&[("flight distance from San Francisco to Tokyo Haneda", "Quantity[8304, \"km\"]")]),
    Entry::run("AirportDistance[from: AirportEnd, to: FlightTown] -> Length", "how far it is from an airport to the airport of a town", Sourced, airports::distance).worked_out().cite(PLANES)
        .ask(&["(flight distance|air distance|air miles) (from|between) {from} (to|and) {to}", "how far is [it] (by plane|by air) from {from} to {to}", "(distance|how far is it) from {from} to {to}"])
        .examples(&[("flight distance from LHR to Singapore", "Quantity[10888, \"km\"]"), ("how far is it by plane from Boston to London Heathrow", "Quantity[5255, \"km\"]")]),
    Entry::run("AirportFlightTime[from: AirportEnd, to: AirportEnd] -> Time", "about how long a plane needs from one airport to another", Machine, airports::time).cite(PLANES).units(&["h"])
        .ask(&["(flight time|flying time|flight duration) (from|between|) {from} (to|and) {to}", "how long (is|does|would) (a|the) (flight|plane) [take] (from|between) {from} (to|and) {to}", "how long does it take to fly from {from} to {to}", "{from} to {to} flight time"]).cards(&[("How far", "AirportDistance[from, to]")])
        .examples(&[("flight time from JFK to LHR", "Quantity[7, \"h\"]"), ("AirportFlightTime[\"LHR airport\", \"heathrow airport\"]", "refused the same airport")]),
    Entry::run("AirportFlightTime[from: FlightTown, to: AirportEnd] -> Time", "about how long a plane needs from a town to an airport", Machine, airports::time).cite(PLANES).units(&["h"])
        .ask(&["(flight time|flying time|flight duration) (from|between|) {from} (to|and) {to}", "how long (is|does|would) (a|the) (flight|plane) [take] (from|between) {from} (to|and) {to}"])
        .examples(&[("flight time from Paris to JFK", "Quantity[22/3, \"h\"]")]),
    Entry::run("AirportFlightTime[from: AirportEnd, to: FlightTown] -> Time", "about how long a plane needs from an airport to a town", Machine, airports::time).cite(PLANES).units(&["h"])
        .ask(&["(flight time|flying time|flight duration) (from|between|) {from} (to|and) {to}", "how long (is|does|would) (a|the) (flight|plane) [take] (from|between) {from} (to|and) {to}"])
        .examples(&[("flight time from SFO to Tokyo", "Quantity[41/4, \"h\"]")]),
    // ---------- buildings, ships, aircraft ----------
    Entry::run("LandmarkHeight[thing: HighThing] -> Length", "the height of a famous building, tower, statue, bridge or dam", Sourced, things::height).cite(THINGS)
        .ask(&["height of {thing}", "{thing} height", "how (tall|high) (is|was) {thing}", "how many (meters|metres|feet) (tall|high) is {thing}"]).cards(&[("In short", "LandmarkCard[thing]")])
        .examples(&[("height of eiffel tower", "Quantity[330, \"m\"]"), ("how tall is the empire state building", "Quantity[381, \"m\"]"), ("how tall is the statue of liberty", "Quantity[46, \"m\"]"), ("LandmarkHeight[\"Tower of London\"]", "refused needs a building"), ("LandmarkHeight[\"London Bridge\"]", "refused no figure for the height")]),
    Entry::run("LandmarkLength[thing: LongThing] -> Length", "the length of a famous bridge, dam, tunnel, canal, ship or aircraft", Sourced, things::length).cite(THINGS)
        .ask(&["(length|total length) of {thing}", "{thing} length", "how long (is|was) {thing}", "how many (meters|metres|feet|miles|km) long is {thing}"]).cards(&[("In short", "LandmarkCard[thing]")])
        .examples(&[("golden gate bridge length", "Quantity[2737, \"m\"]"), ("how long is the channel tunnel", "Quantity[5045/100, \"km\"]"), ("how long was the titanic", "Quantity[2691/10, \"m\"]"), ("LandmarkLength[\"Boeing 747\"]", "refused its models differ")]),
    Entry::run("BridgeSpan[bridge: Bridge] -> Length", "the longest part of a bridge between two supports", Sourced, things::span).cite(THINGS)
        .ask(&["(span|main span|longest span) of {bridge}", "{bridge} (span|main span)"])
        .examples(&[("main span of the golden gate bridge", "Quantity[1280, \"m\"]"), ("BridgeSpan[\"Charles Bridge\"]", "refused no figure for the span")]),
    Entry::run("FloorCount[building: Skyscraper] -> Integer", "how many floors a famous building has", Sourced, things::floors).cite(THINGS)
        .ask(&["how many (floors|stories|storeys|levels) (does|has|are in|are there in|in) {building} [have]", "(floors|stories|storeys|number of floors) (of|in) {building}", "{building} (floors|stories|storeys)"])
        .examples(&[("how many floors does the empire state building have", "102"), ("FloorCount[\"Burj Khalifa\"]", "163"), ("FloorCount[\"Eiffel Tower\"]", "refused no number of floors")]),
    Entry::run("LandmarkOpened[thing: FixedLandmark] -> Text", "when a famous building, bridge, dam, tunnel or canal was opened or finished", Sourced, things::opened).cite(THINGS).revision(2)
        .ask(&["when was {thing} (built|opened|finished|completed|constructed|inaugurated)", "when did {thing} open", "(year|date) {thing} was (built|opened|finished|completed)", "how old is {thing}", "(what|which) year was {thing} (built|opened|finished|completed)", "{thing} (opening date|opening year|year built)"]).cards(&[("In short", "LandmarkCard[thing]")])
        .examples(&[("when was the eiffel tower built", "\"31 March 1889\""), ("when did the suez canal open", "\"17 November 1869\""), ("when was taipei 101 built", "\"31 December 2004\""), ("LandmarkOpened[\"Stonehenge\"]", "refused needs a building"), ("LandmarkOpened[\"Leaning Tower of Pisa\"]", "refused no single date")]),
    Entry::run("LandmarkCountry[thing: FixedLandmark] -> Text", "the country in which a famous building, bridge, dam, tunnel or canal is", Sourced, things::place).cite(THINGS)
        .ask(&["where is {thing} [located]", "(what|which) country is {thing} in", "in (what|which) country is {thing}", "location of {thing}"]).cards(&[("In short", "LandmarkCard[thing]")])
        .examples(&[("where is the burj khalifa", "\"United Arab Emirates\""), ("where is the channel tunnel", "\"France and United Kingdom\"")]),
    Entry::run("TopThings[sort: LandmarkSort, place: AirportPlace = \"the world\", count: Integer = 10, from: Integer = 1, by: LandmarkOrder = \"height\"] -> List", "the tallest buildings, towers, statues and dams, the longest bridges and tunnels", Sourced, things::top).cite(THINGS)
        .examples(&[("tallest building", "{\"Burj Khalifa\" -> Quantity[828, \"m\"]}"), ("3 tallest buildings in the world", "{\"Burj Khalifa\" -> Quantity[828, \"m\"], \"Merdeka 118\" -> Quantity[6789/10, \"m\"], \"Shanghai Tower\" -> Quantity[632, \"m\"]}"), ("tallest building in europe", "{\"Lakhta Center\" -> Quantity[462, \"m\"]}"), ("longest tunnel in the world", "{\"Gotthard Base Tunnel\" -> Quantity[5709/100, \"km\"]}"), ("longest suspension bridge in the world", "{\"1915 Çanakkale Bridge\" -> Quantity[2023, \"m\"]}"), ("TopThings[\"bridge\", \"the world\", 5, 1, \"span\"]", "{\"1915 Çanakkale Bridge\" -> Quantity[2023, \"m\"], \"Akashi Kaikyō Bridge\" -> Quantity[1991, \"m\"]}"), ("highest dam in the world", "{\"Shuangjiangkou Dam\" -> Quantity[312, \"m\"]}"), ("TopThings[\"building\", \"asia\", 1]", "{\"Burj Khalifa\" -> Quantity[828, \"m\"]}"), ("tallest building in new york", "{\"One World Trade Center\" -> Quantity[5413/10, \"m\"]}"), ("tallest building in france", "refused best-known buildings only")]),
    Entry::run("ShipSank[ship: Ship] -> Text", "when a famous ship sank", Sourced, things::sunk).cite(THINGS)
        .ask(&["when did {ship} (sink|go down)", "when was {ship} (sunk|lost)", "(sinking|date of sinking|sinking date) of {ship}", "(what|which) (year|day|date) did {ship} (sink|go down)", "{ship} (sinking date|sinking|sank)"]).cards(&[("In short", "LandmarkCard[ship]")])
        .examples(&[("when did the titanic sink", "\"15 April 1912\""), ("ShipSank[\"Lusitania\"]", "\"7 May 1915\""), ("when did the queen mary sink", "refused did not sink")]),
    Entry::run("ShipLaunched[ship: Ship] -> Text", "when a famous ship was launched", Sourced, things::launched).cite(THINGS).revision(2)
        .ask(&["when was {ship} (launched|built|christened)", "launch of {ship}", "{ship} launch date"]).cards(&[("In short", "LandmarkCard[ship]")])
        .examples(&[("when was the titanic built", "\"31 May 1911\""), ("when was the costa concordia launched", "\"2 September 2005\""), ("ShipLaunched[\"Star of the Seas\"]", "refused no day on which")]),
    Entry::run("ShipFirstVoyage[ship: Ship] -> Text", "when a famous ship made its first voyage or came into service", Sourced, things::voyage).cite(THINGS)
        .ask(&["[when was] [the] (maiden voyage|first voyage) of {ship}", "{ship} (maiden voyage|first voyage)", "when did {ship} (first sail|set sail|leave port|sail)", "when did {ship} (leave|go|start|set off|set out|depart|sail) on (its|her|the) (maiden|first) voyage", "when was the (maiden|first) voyage of {ship}"]).cards(&[("In short", "LandmarkCard[ship]")])
        .examples(&[("maiden voyage of the titanic", "\"10 April 1912\""), ("ShipFirstVoyage[\"Fram\"]", "refused no day for the first voyage")]),
    Entry::run("Wingspan[aircraft: Aircraft] -> Length", "the wingspan of a type of aircraft", Sourced, things::wings).cite(THINGS)
        .ask(&["(wingspan|wing span|span) of {aircraft}", "{aircraft} (wingspan|wing span)", "how wide is {aircraft}"]).cards(&[("In short", "LandmarkCard[aircraft]")])
        .examples(&[("wingspan of the airbus a380", "Quantity[798/10, \"m\"]"), ("Wingspan[\"Boeing 747\"]", "refused its models differ")]),
    Entry::run("FirstFlight[aircraft: Aircraft] -> Text", "the first flight of a type of aircraft", Sourced, things::flight).cite(THINGS)
        .ask(&["first flight of {aircraft}", "{aircraft} first flight", "when did {aircraft} first fly", "when was the first flight of {aircraft}", "when was {aircraft} (built|introduced|invented)"]).cards(&[("In short", "LandmarkCard[aircraft]")])
        .examples(&[("first flight of concorde", "\"2 March 1969\""), ("when did the boeing 747 first fly", "\"9 February 1969\"")]),
    Entry::run("LandmarkCard[thing: Landmark] -> List", "what is known here about a famous building, bridge, ship or aircraft", Sourced, things::card).cite(THINGS)
        .ask(&["(facts about|about|facts on|tell me about|information about) {thing}", "{thing} (facts|size|dimensions)", "(size|dimensions) of {thing}", "how (big|large) (is|was) {thing}"])
        .examples(&[("facts about the hoover dam", "{\"name\" -> \"Hoover Dam\", \"what\" -> \"dam\", \"country\" -> \"United States\", \"height\" -> Quantity[2214/10, \"m\"], \"length\" -> Quantity[379, \"m\"], \"opened or finished\" -> \"1936\"}")]),
    // ---------- languages ----------
    Entry::run("LanguageSpeakers[language: SpokenLanguage] -> Integer", "about how many people can speak a language", Sourced, tongues::speakers).cite(CLDR)
        .ask(&["how many people (speak|can speak|know) {language}", "(speakers|number of speakers) of {language}", "number of {language} speakers", "{language} speakers", "how many {language} speakers [are there] [in the world]", "how many speakers does {language} have"]).cards(&[("Where", "LanguageCountries[language]")])
        .examples(&[("how many people speak portuguese", "250000000"), ("LanguageSpeakers[\"Swahili\"]", "refused too far from each other"), ("LanguageSpeakers[\"Klingon\"]", "refused no figure for the language")]),
    Entry::run("LanguageCountries[language: SpokenLanguage] -> List", "the countries where a language is official or widely spoken", Sourced, tongues::lands).cite(CLDR)
        .ask(&["where is {language} spoken", "where do (people|they) speak {language}", "(what|which) countries speak {language}", "who speaks {language}", "(countries|places) (that speak|where people speak|with) {language} [speakers]", "{language} speaking countries", "in (what|which) countries is {language} spoken", "(what|which) countries is {language} spoken in"])
        .examples(&[("where is icelandic spoken", "{\"Iceland\"}"), ("LanguageCountries[\"German\"][[{1, 2}]]", "{\"Germany\", \"Austria\"}"), ("LanguageCountries[\"Klingon\"]", "refused no figure for the language")]),
    Entry::run("SpokenLanguages[count: Integer = 10] -> List", "the languages that most people can speak", Sourced, tongues::most).cite(CLDR)
        .ask(&["[(top|the)] [{count}] [most] (spoken|widely spoken) (languages|language) [(in|of) the world]", "most spoken (languages|language) [(in|of) the world]", "(languages|language) with the most speakers", "(largest|biggest|top) [{count}] languages (in|of|by) (the world|speakers)"])
        .examples(&[("SpokenLanguages[2]", "{\"English\" -> 1700000000, \"Chinese\" -> 1300000000}"), ("SpokenLanguages[0]", "refused 1 to 10")]),
    // ---------- not yet ----------
    Entry::planned("PostcodePlace[code: Text, country: Text] -> Text", "the town of a postcode outside the United States").ask(&["(postcode|post code|plz|postleitzahl) {code} [in] {country}"]),
    Entry::planned("StreetPlace[address: Text] -> Text", "where a street address is").ask(&["where is [the] (street address|house at) {address}"]),
]);
