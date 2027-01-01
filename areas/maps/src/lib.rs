//! Places on the Earth: how far, in which direction, where; maps; mountains, rivers, lakes, islands, deserts and oceans;
//! borders and coasts of countries.
//!
//! Typical questions: distance from paris to tokyo | map of kenya | where is lake baikal | longest rivers in asia | cities within
//! 100 km of vienna | does france border germany | distance to the horizon from 100 m
//! Truth: geodesics against the test set that C. F. F. Karney published for them; heights, lengths and areas from Wikidata and the
//! CIA World Factbook, which are named and both given where they differ; outlines from Natural Earth
//! Traps: A name can be a town, a country, a river and a state; Africa is as large as the map shows it only on some maps; the
//! length of a river or a coast depends on who measures; borders are disputed; the shortest way is not a straight line on a map
//! Later: Ways by road, addresses, time zones on a map, terrain
//!
//! Population, area, capital and currency of a country belong to `quod-facts`, figures of the World Bank to `society`, states,
//! provinces, airports and buildings to `places`.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Certified, Basis::Exact, Basis::Machine, Basis::Sourced, Entry};
mod geodesic;
mod grid;
mod lands;
mod map;
mod pictures;
mod place;
mod shapes;
mod states;
mod things;
mod ways;
use things::{Figure, Sort};

const KARNEY: &str = "C. F. F. Karney, Algorithms for geodesics, J. Geodesy 87 (2013), 43-55, and its test set, doi 10.5281/zenodo.32156";
const WGS: &str = "NGA.STND.0036, World Geodetic System 1984";
const BOOK: &str = "CIA World Factbook, last edition, February 2026";
const NATURE: &str = "Wikidata, and CIA World Factbook, last edition, February 2026";
const EARTH: &str = "Natural Earth 5.2, 1:50 million";
const UTM: &str = "C. F. F. Karney, Transverse Mercator with an accuracy of a few nanometers, J. Geodesy 85 (2011), 475-485; zones by NGA.STND.0037";
const GEOHASH: &str = "G. Niemeyer, geohash.org (2008), with its example u4pruydqqvj";
const NAMES: &str = "GeoNames, positions of towns";
const TIMES: &str = "An assumed speed of 850 km/h, and half an hour for climbing and landing";

pub const AREA: Area = Area::new("maps", "Places and maps", &[
    // ---------- kinds ----------
    Entry::value("GeoPosition", "a place by latitude and longitude in degrees").formed(place::is_position).read(place::read_position).only("°|deg|~n|~ n|~s|~ s|~e|~ e|~w|~ w").said(|e| place::said_place(e)).short(|e| place::said_place(e)).cards(&[("On the map", "GeoGraphics[#]"), ("In degrees, minutes and seconds", "GeoSexagesimal[#]"), ("In the country", "GeoCountry[#]")]).samples(&[("52.5° N, 13.4° E", "GeoPosition[{105/2, 67/5}]"), ("33.9 S 18.4 E", "GeoPosition[{-339/10, 92/5}]")]),
    Entry::kind("GeoPlace", "a town, a country, a mountain, a lake, an island, or latitude and longitude", place::is_place).read(place::read_place).said(place::said_place).samples(&[("Tokyo", "\"Tokyo\""), ("New York", "\"New York\""), ("mount everest", "\"Mount Everest\""), ("48.86 N 2.35 E", "{2443/50, 47/20}")]),
    Entry::kind("MapRegion", "a country, a continent, the world, or a place", place::is_place).read(pictures::read_region).said(place::said_place).samples(&[("kenya", "\"kenya\""), ("Europe", "\"Europe\""), ("the world", "\"the world\"")]),
    Entry::kind("GeoSide", "north, south, east or west", ways::is_side).read(ways::read_side).samples(&[("north", "\"north\""), ("eastern", "\"east\"")]),
    Entry::kind("GeoBearing", "a direction: 45 degrees from north over east, or north-east", ways::is_bearing).read(ways::read_bearing).said(ways::said_bearing).samples(&[("45 degrees", "Quantity[45, \"deg\"]"), ("south-west", "Quantity[225, \"deg\"]")]),
    Entry::kind("GeoLatitude", "a latitude in degrees, north of the equator above 0", ways::is_latitude).read(ways::read_latitude).samples(&[("50 degrees north", "50"), ("the equator", "0"), ("33.9 S", "-339/10")]),
    Entry::kind("GeoCorners", "three or more places in a list", ways::is_corners).samples(&[("", "{{0, 0}, {0, 90}, {90, 0}}")]),
    Entry::kind("GeoMarkList", "two or more places", pictures::is_marks).read(pictures::read_marks).samples(&[("Paris, Rome and Berlin", "{\"Paris\", \"Rome\", \"Berlin\"}")]),
    Entry::kind("TownPeople", "a number of people", ways::is_people).read(ways::read_people).samples(&[("50,000", "50000"), ("1 million people", "1000000")]),
    Entry::kind("Mountain", "a mountain or a volcano", |e| known(e, MOUNTAIN)).read(|t| read(t, MOUNTAIN)).samples(&[("everest", "\"Mount Everest\""), ("mt fuji", "\"Mount Fuji\"")]),
    Entry::kind("River", "a river", |e| known(e, RIVER)).read(|t| read(t, RIVER)).samples(&[("the danube", "\"Danube\""), ("mississippi", "\"Mississippi\"")]),
    Entry::kind("LakeOrOcean", "a lake or an ocean", |e| known(e, WATER)).read(|t| read(if matches!(place::plain(t).as_str(), "mariana trench" | "marianas trench" | "challenger deep") { "pacific ocean" } else { t }, WATER)).samples(&[("lake baikal", "\"Lake Baikal\""), ("the pacific", "\"Pacific Ocean\"")]),
    Entry::kind("NaturalArea", "a lake, an island, a desert or an ocean", |e| known(e, WIDE)).read(|t| read(t, WIDE)).samples(&[("the sahara", "\"Sahara\""), ("lake victoria", "\"Lake Victoria\"")]),
    Entry::kind("NaturalFeature", "a mountain, a river, a lake, an island, a desert or an ocean", |e| e.as_str().is_some_and(|t| things::find(t).is_some())).read(|t| things::find(t).map(|k| quod_expr::Expr::str(things::own_name(k)))).samples(&[("mount etna", "\"Mount Etna\""), ("lake geneva", "\"Lake Geneva\"")]),
    Entry::kind("GeoPart", "the world or a continent", things::is_part).read(things::read_part).samples(&[("europe", "\"Europe\""), ("the world", "\"the world\"")]),
    Entry::kind("FeatureFacts", "a mountain, a river, a lake, an island, a desert or an ocean, whose name stands alone", |e| e.args_of("FeatureCard").is_some() || e.is_list() && place::at(e) != e && place::is_place(e)).read(|t| things::find(t).map(|k| quod_expr::Expr::call("FeatureCard", vec![quod_expr::Expr::str(things::own_name(k))]))).names(things::every)
        .said(things::said_card).short(things::said_card).cards(&[("On the map", "GeoGraphics[#]")]).samples(&[("mount etna", "FeatureCard[\"Mount Etna\"]")]),
    Entry::kind("FeatureSort", "mountain, river, lake, island, desert or ocean", things::is_sort).read(things::read_sort).samples(&[("rivers", "\"river\""), ("mountain", "\"mountain\"")]),
    Entry::kind("FeatureOrder", "by height, length, area or depth, or smallest", things::is_figure).samples(&[("", "\"height\""), ("", "\"area\"")]),
    Entry::kind("FeatureList", "the highest, longest, largest or deepest of their kind", things::is_top).read(things::read_top).only("highest|tallest|longest|largest|biggest|greatest|deepest|smallest|shallowest").said(things::said_top).short(things::said_top).cards(&[("On the map", "FeatureMap[#]")]).samples(&[("longest rivers in the world", "TopFeatures[\"river\", \"length\", \"the world\", 10, 1]"), ("second highest mountain in africa", "TopFeatures[\"mountain\", \"height\", \"Africa\", 1, 2]"), ("the 3 deepest lakes", "TopFeatures[\"lake\", \"depth\", \"the world\", 3, 1]")]),
    Entry::kind("GeoStep", "so far in one direction from a place", ways::is_step).read(ways::read_step).only("~&north|~&south|~&east|~&west|~&°|~&deg|~& n&of|~& s&of|~& e&of|~& w&of|~& n&from|~& s&from|~& e&from|~& w&from").said(ways::said_step).cards(&[("On the map", "GeoGraphics[#]")]).samples(&[("500 km north-east of paris", "GeoDestination[\"paris\", Quantity[500, \"km\"], Quantity[45, \"deg\"]]")]),
    // ---------- ways ----------
    Entry::run("GeoDistance[a: GeoPlace, b: GeoPlace] -> Length", "how far it is from one place to another as the crow flies", Certified, ways::distance).cite(KARNEY).cite(NAMES)
        .ask(&["(distance|air distance|flight distance|flying distance|straight-line distance) (from|between|of) {a} (to|and|from) {b} [as the crow flies]", "how far [away] (is|is it|are) [it] [from] {a} (to|from|and|away from) {b} [as the crow flies]", "{a} (to|and) {b} distance", "(distance|air distance|flight distance) {a} (to|and) {b}", "as the crow flies [from] {a} to {b}", "how many (kilometers|kilometres|km) (is it|are there|) (from|between|is) {a} (to|and|from) {b}", "{a} {b} (km|kilometers|kilometres|distance in km)", "great circle distance (from|between|) {a} (to|and|) {b}"])
        .cards(&[("The way on the map", "GeoRoute[a, b]"), ("Direction", "GeoDirection[a, b]"), ("In a plane", "FlightTime[a, b]")])
        .examples(&[("distance from paris to tokyo", "Quantity[9736, \"km\"]"), ("GeoDistance[{-41.32, 174.81}, {40.96, -5.5}]", "Quantity[19959679/1000, \"km\"]"), ("how far is it from london to new york", "Quantity[5585, \"km\"]"), ("GeoDistance[{40.6, -73.8}, {51.6, -0.5}]", "Quantity[5551759/1000, \"km\"]"), ("GeoDistance[\"Paris\", \"Paris\"]", "refused the same place"), ("berlin munich km", "Quantity[504, \"km\"]"), ("distance from texas to florida", "Quantity[1293, \"km\"]"), ("GeoDistance[{0, 0}, {0, 180}]", "Quantity[20003931/1000, \"km\"]")]),
    Entry::means("MilesBetween[a: GeoPlace, b: GeoPlace] -> Length", "how many miles it is from one place to another as the crow flies", "Round[ConvertTo[GeoDistance[a, b], \"mi\"], Quantity[1, \"mi\"]]").cite(KARNEY).cite(NAMES)
        .ask(&["how many miles (is it|are there|) (from|between|is) {a} (to|and|from) {b}", "{a} {b} (miles|distance in miles)"]).cards(&[("The way on the map", "GeoRoute[a, b]")])
        .examples(&[("berlin munich miles", "Quantity[313, \"mi\"]"), ("how many miles is it from london to new york", "Quantity[3470, \"mi\"]")]),
    Entry::run("EquatorDistance[place: GeoPlace] -> Length", "how far a place is from the equator, along its meridian", Certified, ways::to_equator).cite(KARNEY).cite(NAMES)
        .ask(&["how far [away] (is|is it) [it] [from] {place} (to|from|and|away from) the equator", "distance (from|between|of) {place} (to|and|from) the equator", "distance (from|between) the equator (to|and) {place}", "how far is the equator from {place}"])
        .examples(&[("how far is it from the north pole to the equator", "Quantity[5000983/500, \"km\"]"), ("EquatorDistance[{45, 0}]", "Quantity[623118/125, \"km\"]"), ("how far is singapore from the equator", "Quantity[143, \"km\"]")]),
    Entry::run("GeoDirection[a: GeoPlace, b: GeoPlace] -> Angle", "in which direction one place lies from another", Certified, ways::direction).cite(KARNEY).cite(NAMES)
        .ask(&["bearing from {a} to {b}", "(bearing|direction|heading|course|azimuth|compass direction|compass bearing) (from|of) {a} (to|from) {b}", "[in] (which|what) direction (do i have to fly|do i fly|to fly|do i have to go|do i go|is it|do i sail) from {a} to {b}", "(which|what) direction is {b} from {a}", "in (which|what) direction (is|lies) {b} from {a}"]).cards(&[("The way on the map", "GeoRoute[a, b]")])
        .examples(&[("bearing from rome to mecca", "Quantity[1231/10, \"deg\"]"), ("GeoDirection[{40.6, -73.8}, {51.6, -0.5}]", "Quantity[256/5, \"deg\"]"), ("GeoDirection[\"Rome\", \"Rome\"]", "refused the same place")]),
    Entry::run("GeoRoute[a: GeoPlace, b: GeoPlace] -> Drawing", "a map with the shortest way between two places", Sourced, pictures::route).worked_out().cite(EARTH).cite(KARNEY)
        .ask(&["(map|show|draw|plot) [of] [the] (way|route|line|flight path|great circle|shortest way) (from|between) {a} (to|and) {b}", "map from {a} to {b}", "(great circle|flight path) (from|between) {a} (to|and) {b}"])
        .examples(&[("Head[GeoRoute[\"Paris\", \"Tokyo\"]]", "Drawing"), ("Last[Select[GeoRoute[{0, 0}, {0, 180}][[1]], MemberQ[#, \"bad\"] &][[1, 2]]]", "{17242.91, 0.}"), ("First[Select[GeoRoute[\"Paris\", \"Tokyo\"][[1]], First[#] == \"text\" &]]", "{\"text\", {-4306.46, 1367.305}, \"Paris\", \"ink\", 1}")]),
    Entry::run("GeoDestination[start: GeoPlace, distance: Length, direction: GeoBearing] -> GeoPosition", "where one comes out after going so far in one direction", Certified, ways::destination).cite(KARNEY).cite(NAMES)
        .ask(&["(go|travel|sail|fly|walk) {distance} {direction} from {start}", "destination {distance} {direction} from {start}", "where (do i arrive|am i) {distance} {direction} of {start}"])
        .examples(&[("GeoDestination[{-32.06, 115.74}, Quantity[20000, \"km\"], Quantity[225, \"deg\"]]", "GeoPosition[{802799/25000, -255837/4000}]"), ("500 km north-east of paris", "GeoPosition[{1298/25, 749/100}]"), ("Round[N[GeoDestination[{0, 0}, Quantity[20037.508342789, \"km\"], Quantity[90, \"deg\"]][[1, 2]]]]", "180")]),
    Entry::kind("WayAndBearing", "metres and degrees from north over east: {111319.49, 90}", ways::is_pair).samples(&[("", "{111319.49, 90}"), ("", "{Quantity[500, \"km\"], 45}")]),
    Entry::means("GeoDestination[start: GeoPlace, way: WayAndBearing] -> GeoPosition", "the same with the distance, in metres if it is a number, and the direction in one list", "GeoDestination[start, If[NumberQ[way[[1]]], Quantity[way[[1]], \"m\"], way[[1]]], If[NumberQ[way[[2]]], Quantity[way[[2]], \"deg\"], way[[2]]]]").cite(KARNEY)
        .examples(&[("GeoDestination[GeoPosition[{0, 0}], {111319.49, 90}]", "GeoPosition[{0, 1}]")]),
    Entry::run("GeoMidpoint[a: GeoPlace, b: GeoPlace] -> GeoPosition", "the place halfway between two places", Certified, ways::midpoint).cite(KARNEY).cite(NAMES)
        .ask(&["(midpoint|halfway point|middle|half way point|point halfway|midway point) (between|of) {a} and {b}", "(halfway|half way|midway) between {a} and {b}", "what (lies|is|) halfway between {a} and {b}"])
        .examples(&[("GeoMidpoint[{0, 0}, {0, 90}]", "GeoPosition[{0, 45}]"), ("midpoint between london and new york", "GeoPosition[{5239/100, -1032/25}]")]),
    Entry::run("GeoAntipode[place: GeoPlace] -> GeoPosition", "the place on the opposite side of the Earth", Certified, ways::antipode).cite(WGS).cite(NAMES)
        .ask(&["(opposite point|antipode|antipodes|antipodal point|opposite side of the earth|opposite side of the world|other side of the earth|other side of the world|point opposite) (of|to|from) {place}", "{place} antipode", "[what is] (on the|) (opposite|other) side of the (earth|world|globe) from {place}", "opposite {place} on the (globe|earth|map|world)", "if i dig through the earth (from|in) {place}"])
        .examples(&[("opposite point of madrid", "GeoPosition[{-2021/50, 1763/10}]"), ("GeoAntipode[{12, -34}]", "GeoPosition[{-12, 146}]")]),
    Entry::run("FlightTime[a: GeoPlace, b: GeoPlace] -> Time", "how long a plane needs between two places, roughly", Machine, ways::flight).cite(TIMES).units(&["h"])
        .ask(&["(flight time|flying time|flight duration) (from|between) {a} (to|and) {b}", "how long (is|does|would) (a|the) (flight|plane) [take] (from|between) {a} (to|and) {b}", "how long does it take to fly from {a} to {b}", "how many hours (is the flight|is it by plane|by plane|) from {a} to {b}", "{a} to {b} flight time"])
        .examples(&[("flight time from london to new york", "Quantity[85/12, \"h\"]")]),
    Entry::run("NearbyCities[place: GeoPlace, distance: Length = Quantity[50, \"km\"], people: TownPeople = 20000] -> List", "towns around a place with their distances", Sourced, ways::nearby).cite(NAMES).cite(KARNEY)
        .ask(&["(cities|towns|city|places) (within|in a radius of|less than|closer than|at most) {distance} (of|from|around|to) {place}", "(cities|towns|places) (near|around|close to) {place} [within {distance}]", "(cities|towns) with (more than|over|at least) {people} [people] within {distance} (of|from) {place}", "(cities|towns) (within|in) [a radius of] {distance} (of|from|around) {place} with (more than|over|at least) {people} [people]"]).cards(&[("On the map", "GeoGraphics[place]")])
        .examples(&[("NearbyCities[\"Zurich\", Quantity[50, \"km\"], 100000]", "{\"Winterthur, Switzerland\" -> Quantity[20, \"km\"]}")]),
    Entry::run("FurtherOut[side: GeoSide, a: GeoPlace, b: GeoPlace] -> Text", "which of two places lies farther north, south, east or west", Sourced, ways::further).cite(NAMES)
        .ask(&["(which|what|who) (city|place|one|country|town|) (is|lies) (further|farther|more) [to the] {side} {a} or {b}", "(is|lies) {a} or {b} (further|farther|more) [to the] {side}", "(further|farther|more) {side} {a} or {b}"]).cards(&[("Between them", "GeoRoute[a, b]")])
        .examples(&[("which is further north, rome or new york", "\"Rome, Italy\""), ("FurtherOut[\"south\", \"Rome\", \"New York\"]", "\"New York City, New York, United States\"")]),
    Entry::run("LiesBeyond[a: GeoPlace, side: GeoSide, b: GeoPlace] -> Truth", "whether one place lies north, south, east or west of another", Sourced, ways::is_beyond).cite(NAMES)
        .ask(&["is {a} (further|farther|more|) {side} (of|than) {b}", "(does|lies) {a} [lie] (further|farther|more|) [to the] {side} (of|than) {b}"])
        .examples(&[("is rome north of new york", "True"), ("LiesBeyond[\"Rome\", \"west\", \"Berlin\"]", "True")]),
    Entry::planned("DrivingDistance[a: GeoPlace, b: GeoPlace] -> Length", "how far it is by road, and how long it takes: there are no roads here yet, only the distance as the crow flies")
        .ask(&["how far (is it|is it to drive|do i have to drive) from {a} to {b} (by car|by road|by train|by bus|on foot|by bike|on the road)", "how far is it to (drive|walk|cycle) from {a} to {b}", "(driving|road|walking|train) distance (from|between) {a} (to|and) {b}", "how long is it from {a} to {b} (by car|by road|by train|by bus|on foot|by bike)", "how long does it take to (drive|walk|cycle) from {a} to {b}", "(route|directions|way|drive|train) from {a} to {b}", "how long is the (drive|train ride) from {a} to {b}"]),
    // ---------- positions ----------
    Entry::run("GeoCoordinates[place: GeoPlace] -> GeoPosition", "latitude and longitude of a place", Sourced, ways::coordinates).cite(NAMES).cite(NATURE)
        .ask(&["(coordinates|gps coordinates|geographic coordinates|latitude and longitude|latitude|longitude|position|geographic position|lat long|gps) (of|for) {place}", "{place} (coordinates|gps coordinates|latitude|longitude|latitude and longitude)", "[convert] {place} (to|in|into|as) (decimal degrees|decimal)"])
        .examples(&[("coordinates of berlin", "GeoPosition[{1313/25, 1341/100}]"), ("GeoCoordinates[{40.5, -3}]", "GeoPosition[{81/2, -3}]"), ("convert 40°26'46\"N 79°58'56\"W to decimal degrees", "GeoPosition[{4044611/100000, -3999111/50000}]"), ("GeoCoordinates[\"Xyzzyville\"]", "refused is not in the table here")]),
    Entry::run("FeaturePlace[feature: NaturalFeature] -> GeoPosition", "where a mountain, a river, a lake, an island, a desert or an ocean lies", Sourced, ways::coordinates).cite(NATURE)
        .ask(&["(where is|where does|where are|location of|where lies|where) {feature}"]).cards(&[("On the map", "GeoGraphics[feature]")])
        .examples(&[("where is lake baikal", "GeoPosition[{5363/100, 2704/25}]"), ("where is mount kilimanjaro", "GeoPosition[{-307/100, 934/25}]")]),
    Entry::run("GeoSexagesimal[position: GeoPlace] -> Text", "a position in degrees, minutes and seconds", Machine, ways::sixty).cite(WGS)
        .ask(&["{position} in degrees minutes [and] seconds", "{position} in (dms|dms format)", "convert {position} to (dms|degrees minutes seconds)"])
        .examples(&[("GeoSexagesimal[{40.7128, -74.006}]", "\"40° 42′ 46″ N, 74° 0′ 22″ W\""), ("51.5 N 0.125 W in degrees minutes and seconds", "\"51° 30′ 0″ N, 0° 7′ 30″ W\"")]),
    Entry::kind("GridReference", "a position in the grid UTM: zone and letter, east and north in metres", grid::is_utm).read(grid::read_utm).samples(&[("33U 391000 5820000", "\"33U 391000 5820000\""), ("31 U 452483 mE 5411718 mN", "\"31U 452483 5411718\"")]),
    Entry::kind("GeohashCode", "a geohash, a position as letters and digits", grid::is_hash).read(grid::read_hash).samples(&[("u4pruydqqvj", "\"u4pruydqqvj\""), ("9q8yyk", "\"9q8yyk\"")]),
    Entry::run("UTMPosition[place: GeoPlace] -> List", "zone, east and north of a place in the grid UTM, as on topographic maps", Machine, grid::utm).cite(UTM).cite(NAMES)
        .ask(&["(utm|utm coordinates|utm position|utm grid reference) (of|for) {place}", "{place} (in|to|as|into) (utm|utm coordinates)", "convert {place} to utm", "(what|which) utm zone is {place} in", "in (what|which) utm zone (is|lies) {place}", "(utm zone|zone utm) (of|for) {place}", "{place} (utm|utm zone|utm coordinates)"])
        .examples(&[("utm coordinates of 48.8566, 2.3522", "{\"zone\" -> \"31U\", \"east\" -> Quantity[452483, \"m\"], \"north\" -> Quantity[5411717, \"m\"]}"), ("which utm zone is new york in", "{\"zone\" -> \"18T\", \"east\" -> Quantity[584, \"km\"], \"north\" -> Quantity[4507, \"km\"]}"), ("UTMPosition[{60.39, 5.32}][[1]]", "\"zone\" -> \"32V\""), ("UTMPosition[{85, 0}]", "refused near the poles")]),
    Entry::run("FromUTM[grid: GridReference] -> GeoPosition", "latitude and longitude of a position in the grid UTM", Machine, grid::from_utm).cite(UTM)
        .ask(&["convert [utm] {grid} (to|into) (degrees|latitude and longitude|lat long|lat lon|gps|decimal degrees|coordinates)", "(utm|utm coordinates|utm position) {grid} [(to|in) (degrees|latitude and longitude|lat long|lat lon|gps)]", "{grid} (to|in|into) (degrees|latitude and longitude|lat long|lat lon|gps|wgs84|decimal degrees)", "where is (utm|) {grid}", "{grid} utm"]).laws(&["FromUTM[\"31U 452483 5411717\"][[1, 1]] == 488566/10000"])
        .examples(&[("convert UTM 32U 691604 5334758 to latitude and longitude", "FromUTM[\"32U 691604 5334758\"]"), ("utm 33U 391000 5820000", "GeoPosition[{65649/1250, 669677/50000}]"), ("FromUTM[\"33S 391000 5820000\"]", "refused does not fit"), ("FromUTM[\"50E 623067 3220828\"]", "GeoPosition[{-305639/5000, 11928491/100000}]")]),
    Entry::run("GeohashOf[place: GeoPlace, length: Integer = 9] -> Text", "a position as a geohash, the short code of letters and digits", Exact, grid::hash).cite(GEOHASH)
        .ask(&["geohash (of|for) {place}", "{place} (geohash|to geohash|as geohash|as a geohash|in geohash)"])
        .examples(&[("GeohashOf[{57.64911, 10.40744}, 11]", "\"u4pruydqqvj\""), ("geohash of 57.64911, 10.40744", "\"u4pruydqq\""), ("geohash of paris", "\"u09tv\""), ("GeohashOf[\"Paris\", 20]", "refused from 1 to 12")]),
    Entry::run("FromGeohash[code: GeohashCode] -> GeoPosition", "the middle of the field that a geohash stands for", Exact, grid::from_hash).cite(GEOHASH)
        .ask(&["(geohash|decode geohash|geohash decode|where is geohash|geohash code) {code} [(to coordinates|to lat long)]", "{code} geohash (to coordinates|to lat long|decode|)"])
        .examples(&[("geohash u4pruydqqvj", "GeoPosition[{5764911/100000, 1040744/100000}]"), ("FromGeohash[\"ezs42\"]", "GeoPosition[{426/10, -56/10}]")]),
    Entry::run("GeoCountry[position: GeoPosition] -> Text", "the country in which a position lies", Sourced, pictures::land_at).cite(EARTH)
        .ask(&["(which|what) country is (at|in) {position}", "(which|what) country (is|lies) {position} in", "(country|what is) at {position}"])
        .examples(&[("GeoCountry[GeoPosition[{10, 20}]]", "\"Chad\""), ("which country is at 48.86 N 2.35 E", "\"France\""), ("GeoCountry[GeoPosition[{0, -30}]]", "\"no country: the sea, or an island too small for the map here\"")]),
    Entry::run("GeoGraphics[region: MapRegion = \"the world\"] -> Drawing", "a map of a country, a continent, the world or the lands around a place", Sourced, pictures::map).cite(EARTH)
        .ask(&["map of {region}", "map {region}", "(map|political map|outline map|blank map) (of|for) {region}", "(show|draw|plot) [me] (a|the|) map of {region}", "(show|draw) [me] {region} on (a|the) map", "{region} (map|on a map|on the map)", "where on (earth|the map) is {region}", "world map"])
        .examples(&[("Head[GeoGraphics[\"kenya\"]]", "Drawing"), ("Head[GeoGraphics[]]", "Drawing"), ("Head[GeoGraphics[\"Europe\"]]", "Drawing"), ("GeoGraphics[\"Xyzzyville\"]", "refused is not in the table here"), ("First[Select[GeoGraphics[\"kenya\"][[1]], First[#] == \"text\" &]]", "{\"text\", {-101.758, -200.493}, \"Nairobi\", \"ink\", 1}")]),
    Entry::run("RiverMap[river: River] -> Drawing", "the course of a river on a map", Sourced, pictures::river).cite(EARTH)
        .ask(&["where (does|do) {river} (flow|run)", "(course|way) of {river}", "map of the river {river}"])
        .examples(&[("RiverMap[\"Niger\"]", "GeoGraphics[\"Niger River\"]"), ("Head[RiverMap[\"Danube\"]]", "Drawing")]),
    Entry::run("GeoMarks[places: GeoMarkList] -> Drawing", "a map with several places", Sourced, pictures::marks).cite(EARTH).cite(NAMES)
        .ask(&["(map|show|draw) (with|of|showing|) {places} on (a|the|one) map", "map (with|showing|of) {places}"])
        .examples(&[("Head[GeoMarks[{\"Paris\", \"Rome\", \"Athens\"}]]", "Drawing"), ("First[Select[GeoMarks[{\"Paris\", \"Rome\", \"Athens\"}][[1]], First[#] == \"text\" &]]", "{\"text\", {-808.53, 590.49}, \"Paris\", \"ink\", 1}")]),
    Entry::means("GeoListPlot[places: GeoMarkList] -> Drawing", "a map with several places", "GeoMarks[places]").cite(EARTH).cite(NAMES).examples(&[("Head[GeoListPlot[{{48.2, 16.37}, {41.9, 12.5}}]]", "Drawing"), ("GeoListPlot[{\"Paris\", \"Rome\"}]", "GeoMarks[{\"Paris\", \"Rome\"}]")]),
    Entry::kind("GeoWays", "ways over the ground: {GeoPath[{{48.2, 16.37}, {41.9, 12.5}}]}", pictures::are_ways).samples(&[("", "{GeoPath[{{48.2, 16.37}, {41.9, 12.5}}]}"), ("", "{GeoPath[{\"Paris\", \"Rome\", \"Athens\"}]}")]),
    Entry::run("GeoGraphics[ways: GeoWays] -> Drawing", "a map with the shortest ways from each place to the next", Sourced, pictures::ways).worked_out().cite(EARTH).cite(KARNEY)
        .examples(&[("Head[GeoGraphics[{GeoPath[{{48.2, 16.37}, {41.9, 12.5}}]}]]", "Drawing"), ("Map[#[[2]] &, Select[GeoGraphics[{GeoPath[{{48.2, 16.37}, {41.9, 12.5}}]}][[1]], First[#] == \"disc\" &]]", "{{151.3579, 350.3449}, {-151.3579, -350.3449}}"), ("Total[Select[Flatten[GeoGraphics[{GeoPath[{{48.2, 16.37}, {41.9, 12.5}}]}][[1]]], NumberQ]]", "278257.970779236"), ("GeoGraphics[{GeoPath[{{1, 1}, {1, 1}}]}]", "refused the same")]),
    Entry::kind("LandValues", "countries with a number for each: {\"Italy\" -> 3, \"Austria\" -> 8}", pictures::are_values).samples(&[("", "{\"Italy\" -> 3, \"Austria\" -> 8}")]),
    Entry::run("GeoRegionValuePlot[values: LandValues] -> Drawing", "a map with each country in a stronger colour, the larger its number", Sourced, pictures::values).worked_out().cite(EARTH)
        .examples(&[("Head[GeoRegionValuePlot[{\"Italy\" -> 3, \"Austria\" -> 8}]]", "Drawing"), ("Map[#[[3]] &, Select[GeoRegionValuePlot[{\"Italy\" -> 3, \"Austria\" -> 8}][[1]], First[#] == \"text\" &]]", "{\"Italy\", \"Austria\"}"), ("Total[Select[Flatten[GeoRegionValuePlot[{\"Italy\" -> 3, \"Austria\" -> 8}][[1]]], NumberQ]]", "1465290.1739999987"), ("GeoRegionValuePlot[{\"Xyzzy\" -> 3, \"Austria\" -> 8}]", "refused is not in the table")]),
    Entry::kind("MapFigure", "what countries are compared by on a map: population, GDP per capita, life expectancy, area and some more", pictures::is_measure).read(pictures::read_measure).samples(&[("population", "\"population\""), ("life expectancy", "\"life\"")]),
    Entry::run("CountryValueMap[region: MapRegion, figure: MapFigure] -> Drawing", "a map of a part of the world with each country in a stronger colour, the larger its figure", Sourced, pictures::by_figure).worked_out().cite(EARTH).cite("World Bank, World Development Indicators")
        .ask(&["[(draw|show)] [me] [(a|the)] map of {region} (coloured|colored|shaded|painted|coloured in|colored in) (by|after|according to) {figure}", "[(draw|show)] [me] [a] (choropleth|choropleth map|heat map) of {figure} (in|of|for) {region}", "[(draw|show)] [me] [(a|the)] [(world|)] map of {figure} (in|of|for) {region}", "{figure} (in|of) {region} (on|as) a map"])
        .examples(&[("Head[CountryValueMap[\"Europe\", \"population\"]]", "Drawing"), ("map of africa coloured by life expectancy", "CountryValueMap[\"Africa\", \"life\"]"), ("CountryValueMap[\"Kenya\", \"population\"]", "refused a part of the world")]),
    Entry::run("FeatureMap[list: FeatureList] -> Drawing", "a map with the highest mountains, the longest rivers and so on", Sourced, pictures::feature_map).cite(EARTH).cite(NATURE)
        .examples(&[("Head[FeatureMap[TopFeatures[\"mountain\", \"height\", \"Africa\", 3]]]", "Drawing"), ("First[Select[FeatureMap[TopFeatures[\"mountain\", \"height\", \"Africa\", 3]][[1]], First[#] == \"text\" &]]", "{\"text\", {397.371, -207.4425}, \"Mount Kilimanjaro\", \"ink\", -1}")]),
    // ---------- mountains, rivers, lakes ----------
    Entry::run("MountainHeight[mountain: Mountain] -> Length", "how high a mountain is above the sea", Sourced, |cx, a| things::figure(cx, &a[0], MOUNTAIN, Figure::Height)).cite(NATURE)
        .ask(&["(height|elevation|altitude) (of|) {mountain}", "how (high|tall|big) (is|) {mountain}", "{mountain} (height|elevation|altitude)", "how many (feet|meters|metres) (high|tall) is {mountain}"]).cards(&[("In short", "FeatureCard[mountain]"), ("On the map", "GeoGraphics[mountain]")])
        .examples(&[("height of everest", "Quantity[8849, \"m\"]"), ("how high is mont blanc", "Quantity[4806, \"m\"]"), ("MountainHeight[\"Denali\"]", "Quantity[6190, \"m\"]"), ("MountainHeight[\"Aconcagua\"]", "Quantity[6962, \"m\"]")]),
    Entry::run("RiverLength[river: River] -> Length", "how long a river is", Sourced, |cx, a| things::figure(cx, &a[0], RIVER, Figure::Length)).cite(NATURE)
        .ask(&["length (of|) {river}", "how long (is|) {river}", "{river} length", "how many (kilometers|kilometres|km|miles) long is {river}"]).cards(&[("On the map", "RiverMap[river]")])
        .examples(&[("how long is the danube", "Quantity[2850, \"km\"]"), ("RiverLength[\"Nile\"]", "Quantity[6650, \"km\"]"), ("RiverLength[\"Mississippi-Missouri\"]", "Quantity[6275, \"km\"]")]),
    Entry::run("WaterDepth[water: LakeOrOcean] -> Length", "how deep a lake or an ocean is at its deepest place", Sourced, |cx, a| things::figure(cx, &a[0], WATER, Figure::Depth)).cite(NATURE)
        .ask(&["(depth|maximum depth|greatest depth|deepest point) (of|in|) {water}", "how deep is {water}", "{water} (depth|maximum depth)"]).cards(&[("In short", "FeatureCard[water]"), ("On the map", "GeoGraphics[water]")])
        .examples(&[("depth of lake baikal", "Quantity[1642, \"m\"]"), ("WaterDepth[\"Pacific Ocean\"]", "Quantity[10924, \"m\"]"), ("how deep is lake superior", "Quantity[406, \"m\"]")]),
    Entry::run("NaturalSurface[place: NaturalArea] -> Surface", "how large a lake, an island, a desert or an ocean is", Sourced, |cx, a| things::figure(cx, &a[0], WIDE, Figure::Area)).cite(NATURE).units(&["km^2"])
        .ask(&["(area|surface area|size|surface) (of|) {place}", "how (big|large) is {place}", "{place} (area|surface area|size)"]).cards(&[("In short", "FeatureCard[place]"), ("On the map", "GeoGraphics[place]")])
        .examples(&[("how big is lake superior", "Quantity[82350, \"km^2\"]"), ("NaturalSurface[\"Pacific Ocean\"]", "Quantity[168723000, \"km^2\"]"), ("NaturalSurface[\"Lake Victoria\"]", "Quantity[68100, \"km^2\"]")]),
    Entry::run("FeatureCard[thing: NaturalFeature] -> List", "what is known here about a mountain, a river, a lake, an island, a desert or an ocean", Sourced, things::about).cite(NATURE).cite(EARTH)
        .ask(&["(facts|information|info) (about|on) {thing}", "(which|what) (country|countries|continent) is {thing} in", "in (which|what) (country|continent) is {thing}"]).cards(&[("On the map", "GeoGraphics[thing]")])
        .examples(&[("FeatureCard[\"Mount Etna\"]", "{\"name\" -> \"Mount Etna\", \"what\" -> \"mountain\", \"height\" -> Quantity[3403, \"m\"], \"country\" -> \"Italy\", \"position\" -> GeoPosition[{151/4, 1499/100}]}"), ("facts about lake geneva", "{\"name\" -> \"Lake Geneva\", \"what\" -> \"lake\", \"height of its water above the sea\" -> Quantity[372, \"m\"], \"area\" -> Quantity[581, \"km^2\"], \"depth\" -> Quantity[309, \"m\"], \"countries\" -> \"Switzerland, France\", \"position\" -> GeoPosition[{1159/25, 313/50}]}"), ("FeatureCard[\"Xyzzy\"]", "refused needs a mountain")]),
    Entry::run("TopFeatures[sort: FeatureSort, by: FeatureOrder, part: GeoPart = \"the world\", count: Integer = 10, from: Integer = 1] -> List", "the highest mountains, longest rivers, largest lakes, islands, deserts and oceans of the world or of a continent", Sourced, things::top).cite(NATURE)
        .examples(&[("3 longest rivers in the world", "{\"Nile\" -> Quantity[6650, \"km\"], \"Amazon\" -> Quantity[6400, \"km\"], \"Yangtze\" -> Quantity[6300, \"km\"]}"), ("TopFeatures[\"mountain\", \"height\", \"the world\", 3]", "{\"Mount Everest\" -> Quantity[8849, \"m\"], \"K2\" -> Quantity[8611, \"m\"], \"Kanchenjunga\" -> Quantity[8586, \"m\"]}"), ("second highest mountain in the world", "{\"K2\" -> Quantity[8611, \"m\"]}"), ("TopFeatures[\"lake\", \"depth\", \"the world\", 2]", "{\"Lake Baikal\" -> Quantity[1642, \"m\"], \"Lake Tanganyika\" -> Quantity[1433, \"m\"]}"), ("TopFeatures[\"lake\", \"smallest\"]", "refused does not have the small ones")]),
    // ---------- countries ----------
    Entry::run("BorderingCountries[country: Country] -> List", "the neighbours of a country, and how long each border is", Sourced, lands::neighbours).cite(BOOK)
        .ask(&["countries (bordering|next to|around|touching) {country}", "(neighbours|neighbors|neighbouring countries|neighboring countries|bordering countries|borders) of {country} [with length]", "(which|what) countries (border|touch|surround|are next to|share a border with) {country}", "(which|what) countries does {country} (border|share a border with|touch)", "{country} (neighbours|neighbors|borders|bordering countries)", "how many (countries|neighbours|neighbors) (border|does|surround) {country} (have|border|)"]).cards(&[("On the map", "GeoGraphics[country]")])
        .examples(&[("which countries border spain", "{\"Portugal\" -> Quantity[1224, \"km\"], \"France\" -> Quantity[646, \"km\"], \"Andorra\" -> Quantity[63, \"km\"], \"Morocco\" -> Quantity[8, \"km\"], \"Gibraltar\" -> Quantity[6/5, \"km\"]}"), ("BorderingCountries[\"Iceland\"]", "{}")]),
    Entry::run("BorderLength[a: Country, b: Country] -> Length", "how long the border between two countries is", Sourced, lands::border_length).cite(BOOK)
        .ask(&["(length of|) [the] (border|land border|frontier) (between|of|length between) {a} (and|with) {b}", "how long is the (border|frontier) (between|of) {a} (and|with) {b}", "{a} {b} border [length]"])
        .examples(&[("how long is the border between the united states and canada", "Quantity[8891, \"km\"]"), ("BorderLength[\"France\", \"Spain\"]", "Quantity[646, \"km\"]"), ("BorderLength[\"France\", \"Poland\"]", "refused no border on land")]),
    Entry::run("CountriesTouch[a: Country, b: Country] -> Truth", "whether two countries have a common border on land", Sourced, lands::touches).cite(BOOK)
        .ask(&["(does|do) {a} (border|touch|share a border with|have a border with|border on|border with) {b}", "(do|does) {a} and {b} (share a border|have a common border|touch|border|border each other)", "is {a} (next to|bordering|a neighbour of|a neighbor of) {b}"]).cards(&[("On the map", "GeoGraphics[a]")])
        .examples(&[("does france border germany", "True"), ("CountriesTouch[\"Spain\", \"Italy\"]", "False")]),
    Entry::run("CoastLength[country: Country] -> Length", "how long the coast of a country is", Sourced, lands::coast).cite(BOOK)
        .ask(&["(coastline|coast|length of the coast|length of the coastline|coastline length|length of coastline) (of|in) {country}", "how (long|much) (is|) [the] (coast|coastline) (of|does|has) {country} [have]", "{country} (coastline|coast length|coastline length)"])
        .examples(&[("coastline of norway", "Quantity[25148, \"km\"]"), ("CoastLength[\"Austria\"]", "Quantity[0, \"km\"]")]),
    Entry::run("HighestPoint[country: Country] -> List", "the highest place of a country", Sourced, lands::highest).cite(BOOK)
        .ask(&["(highest|tallest) (point|mountain|peak|elevation) (in|of) {country}", "{country} highest (point|mountain)", "{country} (tallest|highest) (mountain|peak)"]).cards(&[("On the map", "GeoGraphics[country]")])
        .examples(&[("highest mountain in japan", "{\"Mount Fuji\" -> Quantity[3776, \"m\"]}"), ("HighestPoint[\"Netherlands\"]", "{\"Mount Scenery\" -> Quantity[862, \"m\"]}")]),
    Entry::run("LowestPoint[country: Country = \"World\"] -> List", "the lowest place of a country", Sourced, lands::lowest).cite(BOOK).ask(&["lowest (point|elevation|place) (in|of|on) {country}", "lowest (point|place) (on|of) (earth|the earth)", "{country} lowest point"])
        .examples(&[("lowest point in the netherlands", "{\"Zuidplaspolder\" -> Quantity[-7, \"m\"]}"), ("LowestPoint[\"Israel\"]", "{\"Dead Sea\" -> Quantity[-431, \"m\"]}")]),
    Entry::run("LandlockedCountries[part: GeoPart = \"the world\"] -> List", "countries without a coast at an ocean", Sourced, lands::landlocked).cite(BOOK)
        .ask(&["landlocked countries (in|of) {part}", "(list of|all|which are the|the|) landlocked countries", "(which|what) countries (are landlocked|have no coast|have no access to the sea)", "(which|what) countries in {part} (are landlocked|have no coast|have no access to the sea)", "countries (without|with no) (a coast|coast|access to the sea)"])
        .examples(&[("landlocked countries in south america", "{\"Bolivia\", \"Paraguay\"}"), ("Length[LandlockedCountries[\"Europe\"]]", "15"), ("Length[LandlockedCountries[]]", "45")]),
    Entry::kind("LandCode", "the two letters of a country: CH", lands::is_code).read(lands::read_code).samples(&[("CH", "\"CH\""), ("us", "\"US\"")]),
    Entry::run("CountryOfCode[code: LandCode] -> Text", "the country that two letters stand for", Sourced, lands::of_code).cite("ISO 3166-1, two letters, as in the CIA World Factbook")
        .ask(&["(which|what) country (has|uses) [the] [(country|iso|two letter)] code {code}", "(which|what) country is {code}", "country [(with|for)] [the] [iso] code {code}", "(country code|iso code|iso country code|iso 3166) {code}"])
        .examples(&[("which country has the code CH", "\"Switzerland\""), ("country code de", "\"Germany\"")]),
    // ---------- the Earth ----------
    Entry::run("HorizonDistance[height: Length] -> Length", "how far the horizon is, seen from a height above the sea", Machine, ways::horizon).cite("Pythagoras on a round Earth; the bending of light with 7/6 of its radius as in A. T. Young, Distance to the Horizon").units(&["km"])
        .ask(&["distance to the horizon from {height}", "(distance to|distance of|how far is|how far away is) the horizon (from|at|from a plane at|from an airplane at|from a ship at|seen from|from a height of|at a height of|for a height of) (a height of|an altitude of|a|) {height} (height|tower|high|up|above the sea|altitude|)", "horizon distance (from|at|for) {height}", "how far can (you|i|one|we) see from (a|the top of a) {height} (high|tall) (tower|building|hill|mountain|cliff|lighthouse|ship|mast)", "how far can (you|i|one|we) see (from|at) (a height of|an altitude of|) {height} (up|high|above the sea|)"])
        .examples(&[("distance to the horizon from 100 m", "Quantity[357/10, \"km\"]"), ("HorizonDistance[Quantity[1.7, \"m\"]]", "Quantity[47/10, \"km\"]"), ("HorizonDistance[Quantity[-5, \"m\"]]", "refused how high the eyes are")]),
    Entry::run("EarthCircumference[] -> Length", "the way once around the equator", Machine, ways::circumference).cite(WGS).units(&["km"])
        .ask(&["[the] (circumference|girth) of [the] earth [(at|around|along) the equator]", "[the] earth circumference", "how (long|big around) is the (equator|earth)", "length of the equator", "how far is it around (the earth|the world|the equator)"])
        .examples(&[("circumference of the earth", "Quantity[40075017/1000, \"km\"]")]),
    Entry::run("EarthRadiusAt[latitude: GeoLatitude] -> Length", "from the centre of the Earth to the level of the sea at a latitude", Machine, ways::radius).cite(WGS).units(&["km"])
        .ask(&["(radius of [the] earth|earth radius) at (a latitude of|latitude|the|) {latitude}"])
        .examples(&[("EarthRadiusAt[45]", "Quantity[636749/100, \"km\"]"), ("EarthRadiusAt[90]", "Quantity[794594/125, \"km\"]"), ("EarthRadiusAt[0]", "Quantity[6378137/1000, \"km\"]")]),
    Entry::run("DegreeLength[latitude: GeoLatitude] -> List", "how long one degree of longitude and one degree of latitude are", Machine, ways::degree).cite(WGS)
        .ask(&["(length|size) of (a|one) degree (of longitude|of latitude|) at (a latitude of|latitude|the|) {latitude}", "how (long|big|wide) is (a|one) degree (of longitude|of latitude|) at (latitude|the|) {latitude}", "how many (km|kilometers|kilometres|miles) is (a|one) degree (of longitude|of latitude|) at (latitude|the|) {latitude}"])
        .examples(&[("DegreeLength[45]", "{\"one degree of longitude\" -> Quantity[78847/1000, \"km\"], \"one degree of latitude\" -> Quantity[27783/250, \"km\"]}"), ("DegreeLength[0]", "{\"one degree of longitude\" -> Quantity[111319/1000, \"km\"], \"one degree of latitude\" -> Quantity[55287/500, \"km\"]}")]),
    Entry::run("DegreeLengths[] -> List", "how long a degree of latitude is, and a degree of longitude at the equator", Machine, ways::degrees_long).cite(WGS)
        .ask(&["how (long|big|wide) is (a|one) degree of (latitude|longitude)", "(length|size) of (a|one) degree of (latitude|longitude)", "how many (km|kilometers|kilometres|miles) (is|are in|in) (a|one) degree of (latitude|longitude)", "(one|a|1) degree of (latitude|longitude) in (km|miles|meters|metres)"])
        .examples(&[("how long is one degree of latitude", "{\"one degree of latitude, on average\" -> Quantity[111133/1000, \"km\"], \"at the equator\" -> Quantity[110574/1000, \"km\"], \"at the poles\" -> Quantity[111694/1000, \"km\"], \"one degree of longitude at the equator\" -> Quantity[111319/1000, \"km\"]}")]),
    Entry::run("GeoArea[corners: GeoCorners] -> Surface", "the area on the Earth inside a line around these places", Machine, ways::surface).cite(KARNEY).units(&["km^2"])
        .examples(&[("GeoArea[{{-63.1, -58}, {-72.9, -74}, {-71.9, -102}, {-74.9, -102}, {-74.3, -131}, {-77.5, -163}, {-77.4, 163}, {-71.7, 172}, {-65.9, 140}, {-65.7, 113}, {-66.6, 88}, {-66.9, 59}, {-69.8, 25}, {-70, -4}, {-71, -14}, {-77.3, -33}, {-77.9, -46}, {-74.7, -61}}]", "Quantity[341567592/25, \"km^2\"]"), ("GeoArea[{{0, 0}, {0, 90}, {90, 0}}]", "Quantity[15939550679/250, \"km^2\"]"), ("GeoArea[{{0, 0}, {0, 10}, {0, 20}}]", "refused on one line")]),
]);
const MOUNTAIN: &[Sort] = &[Sort::Mountain];
const RIVER: &[Sort] = &[Sort::River];
const WATER: &[Sort] = &[Sort::Lake, Sort::Ocean];
const WIDE: &[Sort] = &[Sort::Lake, Sort::Ocean, Sort::Island, Sort::Desert];
fn known(e: &quod_expr::Expr, s: &[Sort]) -> bool {
    e.as_str().is_some_and(|t| things::find_as(s, t).is_some())
}
fn read(t: &str, s: &[Sort]) -> Option<quod_expr::Expr> {
    things::find_as(s, t).map(|k| quod_expr::Expr::str(things::own_name(k)))
}
