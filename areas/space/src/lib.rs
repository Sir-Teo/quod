//! Space: stars, constellations, galaxies and nebulae, moons, comets and asteroids, planets of other stars, shooting stars, missions
//! and probes, and the formulas of rockets and starlight.
//!
//! Typical questions: how far is sirius | brightest star | orion constellation | next return of halley's comet | perseids 2027 |
//! how many planets does trappist-1 have | when was hubble launched | how far away is voyager 1 | how many earths fit in the sun |
//! zodiac sign 12 may | who walked on the moon | hohmann transfer from 300 km to 35786 km
//! Truth: IAU Catalog of Star Names, Wikidata, NASA and JPL (Small-Body Database, Horizons, moons, fact sheets), the Open Exoplanet
//! Catalogue, McDowell's catalogue of launches, d3-celestial and the IAU borders; each named with its answer
//! Traps: a sign of the zodiac is no constellation; distances of far stars are known to some per cent only; smaller magnitudes are
//! brighter; names such as Atlas, Juno and Europa mean several things; counts of moons, planets and launches grow
//! Later: where stars and the space station stand now, maps of the sky, launches to come
//!
//! The Sun, the Moon and the planets in the sky belong to `sky`, their figures to `planets`, satellites on circles to `mechanics`,
//! black holes and the universe to `nuclei`, telescopes to `waves`, the first people in space to `people`.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Machine, Basis::Sourced, Entry};
mod base;
mod exoplanets;
mod figures;
mod flights;
mod showers;
mod things;
use things::Sort::{Asteroid, Comet, Deep, Moon, Star};

const SKY: &str = "IAU Catalog of Star Names, 2022, compared with exopla.net/star-names of 2026-12-25; Wikidata, 2026-12-25; NASA, Hubble's Messier Catalog; NASA/JPL Solar System Dynamics";
const BORDERS: &str = "d3-celestial (BSD); IAU borders of the constellations, Roman 1987";
const MDC: &str = "IAU Meteor Data Center; NASA, meteor showers; Astronomical Almanac, low precision Sun";
const WORLDS: &str = "Open Exoplanet Catalogue, October 2023";
const FLOWN: &str = "J. McDowell, General Catalog of Artificial Space Objects; NASA, pages of the missions";
const SHEETS: &str = "NASA Planetary Fact Sheets; NASA/JPL Solar System Dynamics";
const ZONE: &str = "Kopparapu and others, ApJ Letters 787 (2014) L29";
const BATE: &str = "Bate, Mueller, White, Fundamentals of Astrodynamics; WGS 84";
const LIGHT: &str = "OpenStax, Astronomy 2e, 17.1 and 19; Pogson 1856";

pub const AREA: Area = Area::new("space", "Stars and space flight", ENTRIES);
const ENTRIES: &[Entry] = &[
    // ---------- kinds ----------
    Entry::kind("SpaceThing", "a star, a galaxy, a nebula, a moon, a comet, an asteroid, the Sun or a dwarf planet", |e| things::is(e, &[])).read(|t| things::read(t, &[])).said(things::said_name).samples(&[("sirius", "\"Sirius\""), ("orion nebula", "\"Orion Nebula\""), ("titan", "\"Titan\"")]),
    Entry::kind("FarThing", "a star, a galaxy, a nebula, a moon of another planet, a comet, an asteroid or a dwarf planet", |e| things::is(e, &[Star, Deep, Moon, Comet, Asteroid])).read(|t| things::read(t, &[Star, Deep, Moon, Comet, Asteroid])).said(things::said_name).samples(&[("sirius", "\"Sirius\""), ("andromeda galaxy", "\"Andromeda Galaxy\"")]),
    Entry::kind("StarName", "a star, a star cluster, a nebula or a galaxy", |e| things::is(e, &[Star, Deep])).read(|t| things::read(t, &[Star, Deep])).said(things::said_name).samples(&[("betelgeuse", "\"Betelgeuse\"")]),
    Entry::kind("MoonName", "a moon of another planet", |e| things::is(e, &[Moon])).read(|t| things::read(t, &[Moon])).said(things::said_name).samples(&[("titan", "\"Titan\"")]),
    Entry::kind("CometName", "a comet", |e| things::is(e, &[Comet])).read(|t| things::read(t, &[Comet])).said(things::said_name).samples(&[("halley's comet", "\"Halley's Comet\"")]),
    Entry::kind("SpaceThingAlone", "a star, a galaxy, a moon, a comet or an asteroid whose name stands alone", things::is_told).read(things::read_alone).said(things::said).short(things::said).cards(&[("Distance", "SpaceDistance[Last[First[#]]]")]).samples(&[("sirius", "SpaceFacts[\"Sirius\"]"), ("m31", "SpaceFacts[\"Andromeda Galaxy\"]")]),
    Entry::kind("SpaceQuality", "what is asked of a star or a moon: brightness, temperature, size, mass and so on", things::is_quality).read(things::read_quality).samples(&[("brightness", "\"brightness\""), ("temperature", "\"temperature\"")]),
    Entry::kind("SpaceOrder", "an order of stars, galaxies, moons and so on", things::is_rank).samples(&[("", "\"brightest stars\"")]),
    Entry::kind("SpaceRankingAlone", "the brightest, nearest or largest stars, galaxies, moons and so on", things::is_ranking).read(things::read_rank).said(things::said_rank).short(things::said_rank).cards(&[("The first one", "SpaceFacts[First[First[#]]]")]).samples(&[("brightest star", "SpaceRanking[\"brightest stars\", 1]"), ("nearest stars", "SpaceRanking[\"nearest stars\"]")]),
    Entry::kind("MoonedPlanet", "a planet or Pluto", things::is_mooned).read(things::read_mooned).samples(&[("jupiter", "\"Jupiter\"")]),
    Entry::kind("Constellation", "a constellation", figures::is).read(figures::read).samples(&[("orion", "\"Orion\""), ("big dipper", "\"Ursa Major\"")]),
    Entry::kind("ConstellationAlone", "a constellation whose name stands alone", figures::is_told).read(figures::read_alone).said(things::said).short(things::said).cards(&[("Picture", "ConstellationPicture[Last[First[#]]]"), ("Its stars with a name", "ConstellationStars[Last[First[#]]]")]).samples(&[("ursa major", "ConstellationFacts[\"Ursa Major\"]"), ("orion constellation", "ConstellationFacts[\"Orion\"]")]),
    Entry::kind("ExoplanetName", "a planet of another star", exoplanets::is_planet).read(exoplanets::read_planet).samples(&[("kepler-22 b", "\"Kepler-22 b\"")]),
    Entry::kind("PlanetStar", "a star with known planets", exoplanets::is_star).read(exoplanets::read_star).samples(&[("trappist-1", "\"TRAPPIST-1\"")]),
    Entry::kind("ExoplanetAlone", "a planet of another star, or a star with planets, whose name stands alone", exoplanets::is_told).read(exoplanets::read_alone).said(things::said).short(things::said).cards(&[("Where water could be liquid", "HabitableZoneOf[Last[#[[2]]]]")]).samples(&[("trappist-1", "PlanetsOf[\"TRAPPIST-1\"]"), ("proxima centauri b", "ExoplanetFacts[\"Proxima Centauri b\"]")]),
    Entry::kind("ZoneStar", "a star whose size and temperature are known here", exoplanets::is_sunlike).read(exoplanets::read_sunlike).samples(&[("the sun", "\"Sun\"")]),
    Entry::kind("MeteorStream", "a shower of shooting stars", showers::is).read(showers::read).samples(&[("perseids", "\"Perseids\""), ("geminid meteor shower", "\"Geminids\"")]),
    Entry::kind("StreamAlone", "a shower of shooting stars whose name stands alone, or with a year", showers::is_told).read(showers::read_alone).said(showers::said).short(showers::said).cards(&[("Where they seem to come from", "ConstellationPicture[Last[Last[#]]]")]).samples(&[("perseids 2027", "MeteorShower[\"Perseids\", 2027]")]),
    Entry::kind("SpaceMission", "a space mission, a probe, a rover, a telescope in space or a space station", flights::is).read(flights::read).samples(&[("apollo 11", "\"Apollo 11\""), ("hubble telescope", "\"Hubble Space Telescope\"")]),
    Entry::kind("MissionAlone", "a space mission whose name stands alone", flights::is_told).read(flights::read_alone).said(things::said).short(things::said).cards(&[("Rockets sent to orbit in that year", "LaunchesIn[Last[#[[2]]]]")]).samples(&[("apollo 11", "MissionFacts[\"Apollo 11\"]")]),
    Entry::kind("FarProbe", "a probe on its way out of the solar system", flights::is_probe).read(flights::read_probe).samples(&[("voyager 1", "\"Voyager 1\"")]),
    Entry::kind("TripGoal", "the Moon or another planet", flights::is_goal).read(flights::read_goal).samples(&[("mars", "\"Mars\""), ("the moon", "\"Moon\"")]),
    Entry::kind("SpaceBall", "the Sun, a star, a planet, a moon or an asteroid whose size is known", flights::is_ball).read(flights::read_ball).samples(&[("the sun", "\"Sun\""), ("earths", "\"Earth\"")]),
    Entry::kind("ZodiacName", "a sign of the zodiac", figures::is_sign).read(figures::read_sign).samples(&[("aries", "\"Aries\""), ("scorpio", "\"Scorpio\"")]),
    Entry::kind("YearDay", "a day of the year, such as 12 May", figures::is_day).read(figures::read_day).said(figures::said_day).samples(&[("12 may", "{5, 12}"), ("march 3rd, 1990", "{3, 3}")]),
    // ---------- stars, galaxies, moons, comets ----------
    Entry::run("SpaceFacts[thing: SpaceThing] -> List", "what is known of a star, a galaxy, a moon, a comet or an asteroid", Sourced, things::facts).cite(SKY)
        .ask(&["facts about {thing}", "(facts about|tell me about|information about|info on|facts on) {thing}", "what (kind of star is|sort of star is|type of star is) {thing}", "about {thing}"])
        .examples(&[("facts about vega", "{\"name\" -> \"Vega\", \"what it is\" -> \"star\", \"constellation\" -> \"Lyra\", \"brightness\" -> 3/100, \"distance\" -> Quantity[25, \"ly\"], \"spectral type\" -> \"A0Va\", \"surface temperature\" -> Quantity[9550, \"K\"], \"radius in Suns\" -> 141/50, \"mass in Suns\" -> 213/100, \"light in Suns\" -> 60}"), ("SpaceFacts[\"Titan\"][[3]]", "\"diameter\" -> Quantity[5150, \"km\"]"), ("SpaceFacts[\"Zorg\"]", "refused a star, a galaxy")]),
    Entry::run("SpaceDistance[thing: SpaceThing] -> Any", "how far a star, a galaxy or a nebula is away, and when its light left; for moons, comets and dwarf planets their orbit", Sourced, things::distance).cite(SKY)
        .ask(&[])
        .examples(&[("SpaceDistance[\"Polaris\"][[1]]", "\"distance\" -> Quantity[432, \"ly\"]"), ("SpaceDistance[\"Polaris\"][[-1]]", "\"its light left\" -> \"432 years ago\"")]),
    Entry::means("SunDistance[] -> Length", "how far the Sun is away, on average", "SpaceDistance[\"Sun\"]")
        .ask(&["how (far|far away) is the sun [away] (from earth|from us|from here|from the earth|)", "distance (to|of|from earth to|from the earth to) the sun"])
        .examples(&[("how far is the sun", "Quantity[149600000, \"km\"]")]),
    Entry::means("DistanceTo[thing: FarThing] -> Any", "how far a star, a galaxy, a comet or a moon is away", "SpaceDistance[thing]")
        .ask(&["distance to {thing}", "(light|the light) from {thing}", "how long does (light|the light) (from|of|take from|take to reach us from|take to come from) {thing} (take|take to reach us|take to reach the earth|take to get here|need|)", "(distance|distance to|distance of|distance from earth to|distance from the earth to|distance between earth and|light years to) {thing} (from earth|from us|from here|from the earth|) (in km|in kilometers|in kilometres|in miles|in light years|)", "how (far|far away|distant) is {thing} [away] (from earth|from us|from here|from the earth|)", "how (far|far away|distant) is {thing} in (light years|km|kilometers|kilometres|miles)", "how many light years (away is|away|is|to) {thing} [away] (from earth|from us|from here|from the earth|)", "{thing} distance [from earth]", "how far is it to {thing}"])
        .examples(&[("how far is sirius", "{\"distance\" -> Quantity[43/5, \"ly\"], \"in km\" -> Quantity[81400000000000, \"km\"], \"in miles\" -> Quantity[50600000000000, \"miles\"], \"its light left\" -> \"8.6 years ago\"}"), ("distance to the andromeda galaxy", "{\"distance\" -> Quantity[2500000, \"ly\"], \"in km\" -> Quantity[23700000000000000000, \"km\"], \"in miles\" -> Quantity[14700000000000000000, \"miles\"], \"its light left\" -> \"2.5 million years ago\"}"), ("DistanceTo[\"Titan\"]", "Quantity[1221900, \"km\"]")]),
    Entry::run("SpaceValue[thing: SpaceThing, what: SpaceQuality] -> Any", "one figure of a star, a galaxy, a moon, a comet or an asteroid: brightness, temperature, size, radius, mass, type, period, discovery, light, age", Sourced, things::value).cite(SKY)
        .ask(&["{what} of [the] (object|star|moon|comet|asteroid|galaxy|) {thing}", "what {what} (does|has) {thing} [have]"])
        .examples(&[("temperature of betelgeuse", "Quantity[3650, \"K\"]"), ("diameter of titan", "Quantity[5150, \"km\"]"), ("spectral type of vega", "\"A0Va\""), ("SpaceValue[\"Orion Nebula\", \"mass\"]", "refused no figure for the mass")]),
    Entry::means("SpaceSize[thing: SpaceThing] -> Any", "how large a star, a moon or an asteroid is", "SpaceValue[thing, \"size\"]")
        .ask(&["how big is {thing}", "how (big|large|wide) is {thing}", "{thing} (size|diameter)"])
        .examples(&[("how big is ceres", "Quantity[4697/5, \"km\"]")]),
    Entry::means("SpaceMass[thing: SpaceThing] -> Any", "how heavy a star or a moon is", "SpaceValue[thing, \"mass\"]")
        .ask(&["how (heavy|massive) is {thing}", "how much does {thing} weigh", "{thing} (mass|weight)"])
        .examples(&[("how massive is titan", "Quantity[135 10^21, \"kg\"]")]),
    Entry::means("SpaceTemperature[thing: SpaceThing] -> Any", "how hot a star is", "SpaceValue[thing, \"temperature\"]")
        .ask(&["how hot is {thing}", "{thing} (temperature|surface temperature)"])
        .examples(&[("how hot is rigel", "Quantity[12100, \"K\"]")]),
    Entry::means("SpaceBrightness[thing: SpaceThing] -> Any", "how bright a star or a galaxy looks", "SpaceValue[thing, \"brightness\"]")
        .ask(&["how bright is {thing}", "how bright is {thing}", "{thing} (brightness|magnitude|apparent magnitude)", "can i see {thing}", "{thing} (visible to the naked eye|visible|visible from earth|visible with binoculars)"])
        .examples(&[("how bright is vega", "3/100")]),
    Entry::means("SpaceAge[thing: SpaceThing] -> Any", "how old the Sun is", "SpaceValue[thing, \"age\"]")
        .ask(&["how old is {thing}", "{thing} age"])
        .examples(&[("how old is the sun", "Quantity[4600000000, \"yr\"]"), ("SpaceAge[\"Vega\"]", "refused no figure for the age")]),
    Entry::means("SpacePeriod[thing: SpaceThing] -> Any", "how long a moon, a comet or an asteroid needs for one round", "SpaceValue[thing, \"period\"]")
        .ask(&["period of {thing}", "{thing} (period|orbital period)", "how long does {thing} take (to orbit|for one orbit|to go around|to go round|for one round) (around|round|) (the sun|its planet|jupiter|saturn|)", "how often does {thing} (come back|return|come|come around|appear|pass|pass the earth|pass earth)", "how long does it take {thing} to (orbit|go around|go round|circle) (the sun|its planet|jupiter|saturn|mars|neptune|uranus|earth|)"])
        .examples(&[("how often does halley's comet come back", "Quantity[379/5, \"yr\"]")]),
    Entry::means("SpaceDiscovery[thing: SpaceThing] -> Any", "who found a moon, a comet or an asteroid, and when", "SpaceValue[thing, \"discovery\"]")
        .ask(&["who discovered {thing}", "who (discovered|found) {thing}", "{thing} (discovery|discoverer)", "when was {thing} (discovered|found)"])
        .examples(&[("who discovered titan", "\"1655 by C. Huygens\"")]),
    Entry::run("SpaceJourney[thing: SpaceThing, speed: FastSpeed] -> Time", "how long a journey to a star, the Sun or the Moon would take at a speed", Sourced, things::journey).cite(SKY)
        .ask(&["how long (would it take|does it take|will it take|to) [to] (fly|travel|get|go|drive|walk) to {thing} (at|with) {speed}", "(time|travel time|flight time) to {thing} at {speed}", "how long (would it take|does it take|will it take|to) [to] (reach|travel to|get to) {thing} (at|with) {speed}"])
        .examples(&[("how long would it take to fly to proxima centauri at 17 km/s", "Quantity[74900, \"yr\"]"), ("how long would it take to drive to the moon at 100 km/h", "Quantity[160, \"days\"]"), ("how long would it take to get to alpha centauri at 10% of the speed of light", "Quantity[437/10, \"yr\"]"), ("SpaceJourney[\"Vega\", Quantity[400000, \"km/s\"]]", "refused faster than light")]),
    Entry::run("MoonDistance[moon: MoonName, planet: MoonedPlanet] -> Length", "how far a moon is from its planet", Sourced, things::from_planet).cite(SHEETS)
        .ask(&["how (far|far away) is {moon} from {planet}", "distance (between|from|of) {moon} (and|to|from) {planet}"])
        .examples(&[("how far is titan from saturn", "Quantity[1221900, \"km\"]"), ("how far is titan from jupiter", "refused goes round Saturn")]),
    Entry::run("ConstellationOf[thing: StarName] -> Text", "the constellation in which a star, a galaxy or a nebula lies", Sourced, things::in_constellation).cite(SKY)
        .ask(&["constellation of {thing}", "(constellation of|which constellation is|what constellation is|in which constellation is|in what constellation is|what constellation has|which constellation has|which constellation contains) {thing} (in|part of|located in|found in|)", "{thing} (constellation|star constellation)", "where (is|do i find|can i find) [the star] {thing} [in the sky]"])
        .examples(&[("which constellation is betelgeuse in", "\"Orion\""), ("constellation of vega", "\"Lyra\"")]),
    Entry::run("SpaceRanking[order: SpaceOrder, count: Integer = 8, from: Integer = 1] -> List", "the brightest, nearest or largest stars, galaxies, nebulae, moons, asteroids or constellations", Sourced, things::ranking).cite(SKY)
        .ask(&[])
        .examples(&[("brightest star in the night sky", "{\"Sirius\" -> -29/20}"), ("nearest star", "{\"Proxima Centauri\" -> Quantity[17/4, \"ly\"]}"), ("five largest moons", "{\"Ganymede\" -> Quantity[5262, \"km\"], \"Titan\" -> Quantity[5150, \"km\"], \"Callisto\" -> Quantity[4821, \"km\"], \"Io\" -> Quantity[3643, \"km\"], \"Moon\" -> Quantity[3475, \"km\"]}"), ("second largest moon in the solar system", "{\"Titan\" -> Quantity[5150, \"km\"]}"), ("largest asteroid", "{\"Ceres\" -> Quantity[4697/5, \"km\"]}"), ("largest constellation", "{\"Hydra\" -> Quantity[6514/5, \"deg^2\"]}"), ("SpaceRanking[\"nearest stars\", 3, 20]", "refused sure of the first 12")]),
    Entry::run("MoonCount[planet: MoonedPlanet] -> Integer", "how many moons of a planet are known", Sourced, things::moon_count).cite(SHEETS)
        .ask(&["number of moons of {planet}", "does {planet} have (moons|any moons|a moon)", "(number of|how many) (moons|known moons|satellites|natural satellites) (of|does|has|are there around|orbit|around|on) {planet} (have|got|)", "how many (moons|satellites) has {planet} [got]", "{planet} (number of moons|moon count)"]).cards(&[("The largest", "MoonsOf[planet]")])
        .examples(&[("how many moons does jupiter have", "115"), ("how many moons does venus have", "0"), ("number of moons of saturn", "293")]),
    Entry::run("MoonsOf[planet: MoonedPlanet] -> List", "the largest moons of a planet with their diameters", Sourced, things::moons).cite(SHEETS)
        .ask(&["(moons|the moons|names of the moons|list of moons|largest moons|biggest moons|satellites|list the moons) (of|around) {planet}", "{planet} (moons|satellites)"])
        .examples(&[("moons of mars", "{\"Phobos\" -> Quantity[554/25, \"km\"], \"Deimos\" -> Quantity[62/5, \"km\"]}"), ("MoonsOf[\"Venus\"]", "refused has no moon")]),
    Entry::run("CometReturn[comet: CometName, from: DateObject = DateObject[\"Now\"]] -> DateObject", "when a comet comes near the Sun again", Sourced, things::returns).cite(SHEETS)
        .ask(&["next return of {comet} & after {from}", "(when is|) [the] next {comet} [(return|visit)]", "next return of {comet}", "(next return|next appearance|next visit|next perihelion|return|perihelion|next pass) of {comet} & [after] {from}", "(next return|next appearance|next visit|next perihelion|return|perihelion|next pass) of {comet}", "when (is|will|does|can i see|will we see) {comet} (coming back|come back|return|be back|next|next visible|be visible|be seen again|again|back|visible|visible again|next return|be visible again) & [after] {from}", "when (is|will|does|can i see|will we see) {comet} (coming back|come back|return|be back|next|next visible|be visible|be seen again|again|back|visible|visible again|next return|be visible again)", "{comet} (return|next return|next visit|next appearance) & [after] {from}", "{comet} (return|next return|next visit|next appearance)", "when is the next {comet}"])
        .examples(&[("next return of halley's comet after 1 january 2027", "DateObject[{2061, 7, 28}]"), ("CometReturn[\"Comet Hale-Bopp\", DateObject[{2027, 1, 1}]]", "refused will not come back for a very long time")]),
    Entry::run("DwarfPlanets[] -> List", "the five dwarf planets", Sourced, things::dwarfs).cite(SHEETS)
        .ask(&["dwarf planets", "names of the dwarf planets", "which are the dwarf planets", "list of dwarf planets", "the five dwarf planets", "dwarf planets in the solar system", "dwarf planets in our solar system"])
        .examples(&[("dwarf planets", "{\"Ceres\", \"Pluto\", \"Haumea\", \"Makemake\", \"Eris\"}")]),
    Entry::run("IsPlutoAPlanet[] -> Text", "whether Pluto is a planet", Sourced, things::pluto).cite(SHEETS)
        .ask(&["is pluto (a planet|still a planet|a real planet|a dwarf planet)", "why (is|isn't|is not) pluto (a planet|a planet anymore|not a planet|no longer a planet|not a planet anymore)", "why is pluto a dwarf planet"])
        .examples(&[("is pluto a planet", "\"no, a dwarf planet\"")]),
    Entry::means("StarsInMilkyWay[] -> Text", "how many stars there are in our galaxy", "Last[SpaceFacts[\"Milky Way\"][[4]]]")
        .ask(&["number of stars in the milky way", "how many stars (are|) in (the milky way|our galaxy|the galaxy|the milky way galaxy)", "how many stars are (there|) (in|) (the milky way|our galaxy|the galaxy|the milky way galaxy)", "number of stars in (the milky way|our galaxy|the galaxy)", "stars in (the milky way|our galaxy)", "how many stars does the milky way have"])
        .examples(&[("how many stars are in the milky way", "\"more than 100 billion\"")]),
    Entry::means("LargestMoonOf[planet: MoonedPlanet] -> List", "the largest moon of a planet with its diameter", "{First[MoonsOf[planet]]}")
        .ask(&["(largest|biggest) moon (of|around) {planet}", "{planet} (largest|biggest) moon"])
        .examples(&[("largest moon of jupiter", "{\"Ganymede\" -> Quantity[5262, \"km\"]}")]),
    Entry::means("CentralBlackHole[] -> List", "the black hole in the middle of our galaxy", "SpaceFacts[\"Sagittarius A*\"]")
        .ask(&["black hole in the (middle|center|centre) of (the milky way|our galaxy|the galaxy)", "black hole at the (center|centre|heart) of (the milky way|our galaxy|the galaxy)", "is there a black hole in the (middle|center|centre) of (the milky way|our galaxy|the galaxy)"])
        .examples(&[("black hole in the middle of the milky way", "{\"name\" -> \"Sagittarius A*\", \"what it is\" -> \"black hole\", \"constellation\" -> \"Sagittarius\", \"distance\" -> Quantity[26000, \"ly\"], \"mass in Suns\" -> 4020000}")]),
    Entry::run("NextComets[from: DateObject = DateObject[\"Now\"]] -> List", "the comets that come near the Sun next, of those that come back", Sourced, things::next_comets).cite(SHEETS)
        .ask(&["next comet & after {from}", "next comet", "(when is the next comet|which comet comes next|when can i see a comet|next comets|upcoming comets|comets coming soon|will there be a comet soon|comets) & [after] {from}", "(when is the next comet|which comet comes next|when can i see a comet|next comets|upcoming comets|comets coming soon|will there be a comet soon|comets)"])
        .examples(&[("next comet after 1 january 2027", "{\"Comet Encke\" -> DateObject[{2027, 2, 10}], \"Comet Pons-Winnecke\" -> DateObject[{2027, 8, 25}], \"Comet Honda-Mrkos-Pajdusakova\" -> DateObject[{2027, 8, 30}], \"Comet Holmes\" -> DateObject[{2028, 1, 31}], \"Comet Tempel 1\" -> DateObject[{2028, 2, 12}], \"Comet d'Arrest\" -> DateObject[{2028, 3, 31}]}")]),
    // ---------- constellations ----------
    Entry::run("ConstellationFacts[name: Constellation] -> List", "what is known of a constellation: its name, size, brightest star and the month in which it stands highest", Sourced, figures::facts).cite(BORDERS)
        .ask(&["the constellation {name}", "constellation {name}", "(facts about|tell me about|information about|when can i see|when is|best time to see|when to see) (the constellation|the constellation of|constellation) {name} [visible]", "{name} constellation", "about the constellation {name}"]).cards(&[("Picture", "ConstellationPicture[name]"), ("Its stars with a name", "ConstellationStars[name]")])
        .examples(&[("orion constellation", "{\"name\" -> \"Orion\", \"in English\" -> \"Hunter\", \"genitive\" -> \"Orionis\", \"abbreviation\" -> \"Ori\", \"brightest star\" -> \"Rigel\", \"area\" -> Quantity[5941/10, \"deg^2\"], \"place by area\" -> 26, \"highest in the evening in\" -> \"January\", \"rises\" -> \"everywhere north of 77 degrees south\"}")]),
    Entry::run("ConstellationPicture[name: Constellation] -> Picture", "a constellation as it looks in the sky", Sourced, figures::picture).cite(BORDERS)
        .ask(&["draw {name}", "draw the constellation {name}", "(draw|show|picture of|show me|image of|map of|drawing of|what does|plot|sketch) (the constellation|constellation|the constellation of|the) {name} [look like]", "(draw|show|picture of|show me|image of|map of|drawing of|plot) {name} [constellation]", "{name} constellation (picture|map|image|drawing|shape)"])
        .examples(&[("Head[ConstellationPicture[\"Orion\"]]", "Graphics"), ("Part[ConstellationPicture[\"Orion\"], 1, -8]", "Text[\"Betelgeuse\", {-6.65, 0.48}, {-1, 0}]"), ("ConstellationPicture[\"Crux\"][[1, 1]]", "GrayLevel[0.6]")]),
    Entry::run("ConstellationStars[name: Constellation] -> List", "the stars of a constellation that have a name", Sourced, figures::stars).cite(SKY)
        .ask(&["(stars|main stars|brightest stars|names of the stars|which stars are|bright stars) (in|of) (the constellation|constellation|) {name}", "{name} stars"])
        .examples(&[("stars of cassiopeia", "{\"Schedar\" -> 56/25, \"Caph\" -> 57/25, \"Ruchbah\" -> 133/50, \"Segin\" -> 67/20, \"Achird\" -> 173/50, \"Fulu\" -> 369/100, \"Castula\" -> 231/50}")]),
    Entry::means("BrightestStarOf[name: Constellation] -> List", "the brightest star of a constellation", "{First[ConstellationStars[name]]}")
        .ask(&["[what is] [the] (brightest star|main star) (in|of) [the constellation] {name}"])
        .examples(&[("brightest star in orion", "{\"Rigel\" -> 9/50}")]),
    Entry::run("Constellations[] -> List", "the names of the 88 constellations", Sourced, figures::names).cite(BORDERS)
        .ask(&["constellations", "all constellations", "list of constellations", "names of constellations", "the 88 constellations", "names of the constellations"])
        .examples(&[("Length[Constellations[]]", "88"), ("Constellations[][[1]]", "\"Andromeda\"")]),
    Entry::means("ConstellationCount[] -> Integer", "how many constellations there are", "Length[Constellations[]]")
        .ask(&["how many constellations (are there|exist|)", "number of constellations"])
        .examples(&[("how many constellations are there", "88")]),
    Entry::run("ZodiacSign[day: YearDay] -> Text", "the sign of the zodiac for a birthday", Sourced, figures::sign).cite(BORDERS)
        .ask(&["(zodiac sign|star sign|sign of the zodiac|astrological sign|horoscope sign|zodiac|sun sign) (for|of|on|if born|if born on|for someone born on|for people born on|) {day}", "(what|which) (zodiac sign|star sign|sign of the zodiac|astrological sign|sign) (is|am i if i was born on|am i if i was born|am i born on|has|is somebody born on|is someone born on) {day}", "(born|born on|my birthday is|i was born on) {day} (zodiac sign|star sign|zodiac|what is my star sign|what is my zodiac sign|which star sign|what star sign am i|what zodiac sign am i)", "{day} (zodiac sign|star sign|zodiac)", "(star sign|zodiac sign) of (somebody|someone|a person|people) born on {day}"])
        .examples(&[("zodiac sign for 12 may", "\"Taurus\""), ("star sign of 1 january", "\"Capricorn\""), ("ZodiacSign[{2, 19}]", "\"Pisces\"")]),
    Entry::run("ZodiacSigns[] -> List", "the twelve signs of the zodiac and their dates", Sourced, figures::signs).cite(BORDERS)
        .ask(&["zodiac signs", "star signs", "signs of the zodiac", "the twelve signs of the zodiac", "dates of the zodiac signs", "zodiac dates", "zodiac signs dates", "zodiac signs and their dates", "list of zodiac signs", "star sign dates", "zodiac"])
        .examples(&[("ZodiacSigns[][[2]]", "\"Taurus\" -> \"20 April to 20 May\""), ("ZodiacSigns[][[-1]]", "\"Pisces\" -> \"19 February to 20 March\"")]),
    Entry::run("SignDates[sign: ZodiacName] -> Text", "the days of a sign of the zodiac", Sourced, figures::sign_dates).cite(BORDERS)
        .ask(&["(dates|days|dates of|days of|dates for|birthday|birthdays) [of] {sign}", "{sign} (dates|days|birthdays|birth dates|zodiac dates|star sign dates|date range|season)", "(when is|when does) {sign} (start|begin|end|season|)", "when is somebody (a|an) {sign}", "what dates are {sign}", "{sign} birthday (dates|date)"])
        .examples(&[("aries dates", "\"21 March to 19 April\"")]),
    // ---------- shooting stars ----------
    Entry::run("MeteorShower[stream: MeteorStream, year: YearNumber = DateObject[\"Today\"]] -> List", "when a shower of shooting stars is at its best, and how bright the Moon is then", Sourced, showers::facts).cite(MDC)
        .ask(&["best night of the {stream} & in {year}", "best night of the {stream}", "(when are|when is|when do|when will|best night for|best time for|best time to see|when to see|when can i see|peak of|date of|maximum of|night of) [the] {stream} (peak|visible|at their best|best|happen|this year|be|take place|) & [in] {year}", "(when are|when is|when do|when will|best night for|best time for|best time to see|when to see|when can i see|peak of|date of|maximum of|night of) [the] {stream} (peak|visible|at their best|best|happen|this year|be|take place|)", "{stream} (peak|date|dates|maximum|when) & [in] {year}", "{stream} (peak|date|dates|maximum|when)", "best night to see [the] {stream} & [in] {year}", "best night to see [the] {stream}"])
        .examples(&[("perseids 2027", "{\"name\" -> \"Perseids\", \"best night\" -> \"12 to 13 August 2027\", \"Moon lit\" -> Quantity[88, \"%\"], \"meteors an hour\" -> \"50 to 100\", \"some fall from\" -> \"17 July to 24 August\", \"speed\" -> Quantity[59, \"km/s\"], \"dust of\" -> \"comet Swift-Tuttle\", \"seem to come from\" -> \"Perseus\"}"), ("when are the geminids in 2027", "{\"name\" -> \"Geminids\", \"best night\" -> \"14 to 15 December 2027\", \"Moon lit\" -> Quantity[95, \"%\"], \"meteors an hour\" -> \"about 150\", \"some fall from\" -> \"4 to 17 December\", \"speed\" -> Quantity[35, \"km/s\"], \"dust of\" -> \"asteroid Phaethon\", \"seem to come from\" -> \"Gemini\"}"), ("MeteorShower[\"Leonids\", 1700]", "refused 1950 to 2100")]),
    Entry::run("MeteorShowers[year: YearNumber = DateObject[\"Today\"]] -> List", "the nights of a year with many shooting stars", Sourced, showers::of_year).cite(MDC)
        .ask(&["(meteor showers|meteor shower calendar|shooting stars|calendar of meteor showers|meteor shower dates|meteor showers this year|dates of meteor showers|when are there shooting stars|when can i see shooting stars|when are the meteor showers) & (in|for|of|) {year}", "(meteor showers|meteor shower calendar|shooting stars|calendar of meteor showers|meteor shower dates|meteor showers this year|dates of meteor showers|when are there shooting stars|when can i see shooting stars|when are the meteor showers)", "(when is the|) best time to see shooting stars & [in] {year}", "(when is the|) best time to see shooting stars"])
        .examples(&[("meteor showers 2027", "{\"Quadrantids\" -> \"3 to 4 January, Moon 10 % lit\", \"Lyrids\" -> \"22 to 23 April, Moon 93 % lit\", \"Eta Aquariids\" -> \"6 to 7 May, Moon 2 % lit\", \"Alpha Capricornids\" -> \"29 to 30 July, Moon 12 % lit\", \"Southern Delta Aquariids\" -> \"30 to 31 July, Moon 6 % lit\", \"Perseids\" -> \"12 to 13 August, Moon 88 % lit\", \"Draconids\" -> \"8 to 9 October, Moon 69 % lit\", \"Orionids\" -> \"21 to 22 October, Moon 53 % lit\", \"Southern Taurids\" -> \"4 to 5 November, Moon 42 % lit\", \"Northern Taurids\" -> \"9 to 10 November, Moon 86 % lit\", \"Leonids\" -> \"17 to 18 November, Moon 78 % lit\", \"Geminids\" -> \"14 to 15 December, Moon 95 % lit\", \"Ursids\" -> \"22 to 23 December, Moon 19 % lit\"}")]),
    Entry::run("NextMeteorShower[from: DateObject = DateObject[\"Now\"]] -> List", "the next good night for shooting stars", Sourced, showers::next).cite(MDC)
        .ask(&["next meteor shower & after {from}", "next meteor shower", "shooting stars tonight", "are there shooting stars tonight", "can i see shooting stars tonight", "(next meteor shower|when is the next meteor shower|upcoming meteor shower|next shooting stars|when are the next shooting stars|next meteor showers|is there a meteor shower tonight|is there a meteor shower soon) & (after|from|since|) {from}", "(next meteor shower|when is the next meteor shower|upcoming meteor shower|next shooting stars|when are the next shooting stars|next meteor showers|is there a meteor shower tonight|is there a meteor shower soon)"])
        .examples(&[("next meteor shower after 1 december 2027", "{\"name\" -> \"Geminids\", \"best night\" -> \"14 to 15 December 2027\", \"Moon lit\" -> Quantity[95, \"%\"], \"meteors an hour\" -> \"about 150\", \"some fall from\" -> \"4 to 17 December\", \"speed\" -> Quantity[35, \"km/s\"], \"dust of\" -> \"asteroid Phaethon\", \"seem to come from\" -> \"Gemini\"}")]),
    Entry::run("NextMeteorShower[stream: MeteorStream, from: DateObject = DateObject[\"Now\"]] -> List", "the next night on which a stream of shooting stars is at its best", Sourced, showers::next_of).cite(MDC)
        .ask(&["(when is|when are|) [the] next {stream} [(meteor shower|meteors)]", "(when is|when are|) [the] next {stream} [(meteor shower|meteors)] after {from}"])
        .examples(&[("NextMeteorShower[\"Perseids\", DateObject[{2026, 12, 31}]][[2]]", "\"best night\" -> \"12 to 13 August 2027\""), ("NextMeteorShower[\"Perseids\", DateObject[{2027, 8, 12}]][[2]]", "\"best night\" -> \"12 to 13 August 2027\""), ("next perseids after 14 august 2027", "NextMeteorShower[\"Perseids\", DateObject[{2027, 8, 14}]]")]),
    // ---------- planets of other stars ----------
    Entry::run("ExoplanetFacts[planet: ExoplanetName] -> List", "what is known of a planet of another star", Sourced, exoplanets::facts).cite(WORLDS)
        .ask(&["(facts about|tell me about|information about|exoplanet|planet) {planet}", "about {planet}"])
        .examples(&[("kepler-22 b", "{\"name\" -> \"Kepler-22 b\", \"star\" -> \"Kepler-22\", \"radius in Earths\" -> 243/100, \"year\" -> Quantity[290, \"days\"], \"distance from its star\" -> Quantity[849/1000, \"au\"], \"temperature\" -> Quantity[250, \"K\"], \"distance from us\" -> Quantity[587, \"ly\"], \"light it gets, Earth = 1\" -> 11/10, \"found in\" -> 2011, \"found because\" -> \"it darkens its star when it passes in front\"}"), ("ExoplanetFacts[\"Kepler-9999 b\"]", "refused a planet of another star")]),
    Entry::run("PlanetsOf[star: PlanetStar] -> List", "the known planets of a star with the time that each needs for one round", Sourced, exoplanets::of_star).cite(WORLDS)
        .ask(&["planets of {star}", "(planets|exoplanets|known planets|the planets|list the planets) (of|around|orbiting) [the star] {star}", "{star} (planets|system|exoplanets)"]).cards(&[("Where water could be liquid", "HabitableZoneOf[star]")])
        .examples(&[("planets of trappist-1", "{\"TRAPPIST-1 b\" -> Quantity[1511/1000, \"days\"], \"TRAPPIST-1 c\" -> Quantity[1211/500, \"days\"], \"TRAPPIST-1 d\" -> Quantity[81/20, \"days\"], \"TRAPPIST-1 e\" -> Quantity[61/10, \"days\"], \"TRAPPIST-1 f\" -> Quantity[4603/500, \"days\"], \"TRAPPIST-1 g\" -> Quantity[247/20, \"days\"], \"TRAPPIST-1 h\" -> Quantity[1877/100, \"days\"]}"), ("PlanetsOf[\"Vega 9\"]", "refused a star with known planets")]),
    Entry::run("PlanetCountOf[star: PlanetStar] -> Integer", "how many planets of a star are known", Sourced, exoplanets::count).cite(WORLDS)
        .ask(&["number of planets of {star}", "how many (planets|exoplanets|known planets) (does|has|orbit|are around|are there around|circle|go around|are orbiting) [the star] {star} (have|got|)", "number of (planets|exoplanets) (of|around) [the star] {star}"]).cards(&[("The planets", "PlanetsOf[star]")])
        .examples(&[("how many planets does trappist-1 have", "7")]),
    Entry::run("ExoplanetCount[] -> Text", "how many planets of other stars are known", Sourced, exoplanets::number).cite(WORLDS)
        .ask(&["how many (exoplanets|extrasolar planets|planets outside our solar system|planets outside the solar system|planets around other stars|planets of other stars) (are known|are there|have been found|have been discovered|are confirmed|do we know|have we found|exist|)", "number of (exoplanets|known exoplanets|confirmed exoplanets)", "exoplanets"])
        .examples(&[("how many exoplanets are known", "\"more than 6,300\"")]),
    Entry::run("MildExoplanets[count: Integer = 10] -> List", "the nearest small planets at a distance from their star where water could be liquid", Sourced, exoplanets::mild).cite(WORLDS)
        .ask(&["(habitable planets|habitable exoplanets|potentially habitable planets|potentially habitable exoplanets|earth like planets|earth-like planets|planets like earth|earthlike planets|nearest habitable planet|closest habitable planet|nearest habitable planets|nearest earth-like planet|closest earth-like planet|planets where life could exist|planets that could support life|planets in the habitable zone|exoplanets in the habitable zone)", "(closest|nearest) potentially habitable (planet|exoplanet)"])
        .examples(&[("Length[MildExoplanets[3]]", "3"), ("First[MildExoplanets[3]]", "\"Proxima Centauri b\" -> Quantity[211/50, \"ly\"]")]),
    Entry::run("HabitableZone[radius: Number, temperature: Temperature] -> List", "how far from a star water could be liquid on a planet, from the radius of the star in Suns and its temperature", Machine, exoplanets::habitable).cite(ZONE)
        .ask(&["habitable zone (of|for|around) a star [with] [a] radius [of] {radius} (suns|solar radii|times the sun|) [and] [with] [a] temperature [of] {temperature}"])
        .examples(&[("HabitableZone[1, Quantity[5772, \"K\"]]", "{\"from\" -> Quantity[951/1000, \"au\"], \"to\" -> Quantity[42/25, \"au\"]}"), ("HabitableZone[2, Quantity[20000, \"K\"]]", "refused 2600 to 7200 K")]),
    Entry::run("HabitableZoneOf[star: ZoneStar] -> List", "how far from a star water could be liquid on a planet", Machine, exoplanets::habitable_of).cite(ZONE)
        .ask(&["habitable zone of {star}", "(habitable zone|goldilocks zone|green zone|life zone|habitable zone limits) (of|for|around|in) [the star] {star}"])
        .examples(&[("habitable zone of the sun", "{\"from\" -> Quantity[951/1000, \"au\"], \"to\" -> Quantity[42/25, \"au\"]}")]),
    Entry::means("SunZone[] -> List", "where in the solar system water can be liquid", "HabitableZoneOf[\"Sun\"]")
        .ask(&["habitable zone", "goldilocks zone", "the habitable zone"])
        .examples(&[("habitable zone", "{\"from\" -> Quantity[951/1000, \"au\"], \"to\" -> Quantity[42/25, \"au\"]}")]),
    // ---------- space flight ----------
    Entry::run("MissionFacts[mission: SpaceMission] -> List", "what is known of a space mission: launch, rocket, crew and what it did", Sourced, flights::facts).cite(FLOWN)
        .ask(&["facts about {mission}", "(facts about|tell me about|information about|what was|what is|what did|what does) {mission} (do|find|discover|achieve|)", "about {mission}"])
        .examples(&[("apollo 11", "{\"name\" -> \"Apollo 11\", \"launched\" -> DateObject[{1969, 7, 16}], \"by\" -> \"United States\", \"rocket\" -> \"Saturn V\", \"crew\" -> \"Neil Armstrong, Buzz Aldrin, Michael Collins\", \"what it did\" -> \"The first people on the Moon: landed on 20 July 1969, back on 24 July 1969\"}"), ("MissionFacts[\"Apollo 99\"]", "refused a space mission")]),
    Entry::run("LaunchDate[mission: SpaceMission] -> DateObject", "when a space mission was launched", Sourced, flights::launched).cite(FLOWN)
        .ask(&["launch date of {mission}", "when was {mission}", "when (was|did|were) {mission} (launched|launch|start|begin|fly|take off|sent|sent up|sent to space|put into orbit|leave earth|leave the earth|lift off)", "(launch date|launch|launch day|start|date) of [the] {mission}", "{mission} (launch|launch date|start date)"]).cards(&[("The mission", "MissionFacts[mission]")])
        .examples(&[("when was hubble launched", "DateObject[{1990, 4, 24}]"), ("launch date of voyager 1", "DateObject[{1977, 9, 5}]")]),
    Entry::means("SputnikDay[] -> DateObject", "when the first satellite was launched", "LaunchDate[\"Sputnik 1\"]")
        .ask(&["(first satellite|first satellite in space|first artificial satellite|when was the first satellite launched|when was the first satellite|the first satellite)", "when did the space age begin"])
        .examples(&[("when was the first satellite launched", "DateObject[{1957, 10, 4}]")]),
    Entry::run("MissionCrew[mission: SpaceMission] -> List", "who flew on a space mission", Sourced, flights::crew).cite(FLOWN)
        .ask(&["(crew|crew members|astronauts|astronauts of|members of the crew|names of the astronauts|the crew) (of|on|on board|aboard|on board of) {mission}", "{mission} (crew|astronauts|crew members)", "who (was|were|flew|is|were the astronauts|was the crew) (on|in|with|aboard|on board|on board of|of) {mission}"])
        .examples(&[("crew of apollo 11", "{\"Neil Armstrong\", \"Buzz Aldrin\", \"Michael Collins\"}"), ("MissionCrew[\"Voyager 1\"]", "refused Nobody was on board")]),
    Entry::run("MissionRocket[mission: SpaceMission] -> Text", "which rocket carried a mission", Sourced, flights::rocket).cite(FLOWN)
        .ask(&["(rocket|launch vehicle|launcher) (of|for) {mission}", "(which|what) rocket (launched|carried|did|sent|lifted|took) {mission} (use|fly on|up|to space|into space|)"])
        .examples(&[("which rocket launched apollo 11", "\"Saturn V\"")]),
    Entry::run("ProbeDistance[probe: FarProbe, day: DateObject = DateObject[\"Today\"]] -> List", "how far a probe is from the Sun", Sourced, flights::probe_distance).cite(SHEETS)
        .ask(&["how far is {probe} & on {day}", "how far is {probe}", "how far (away|) (is|has) {probe} [away] (travelled|traveled|gone|now|today|from earth|from us|from the sun|from the earth|) & [on] {day}", "how far (away|) (is|has) {probe} [away] (travelled|traveled|gone|now|today|from earth|from us|from the sun|from the earth|)", "(distance|distance to|distance of|distance from earth to|current distance of|position of|speed of|location of) {probe} (now|today|from earth|from the sun|from the earth|) & [on] {day}", "(distance|distance to|distance of|distance from earth to|current distance of|position of|speed of|location of) {probe} (now|today|from earth|from the sun|from the earth|)", "where is {probe} (now|today|right now|currently|) & [on] {day}", "where is {probe} (now|today|right now|currently|)", "how fast is {probe} & [on] {day}", "how fast is {probe}", "{probe} (distance|speed|position|location) [from earth] & [on] {day}", "{probe} (distance|speed|position|location) [from earth]"])
        .examples(&[("how far is voyager 1 on 1 january 2027", "{\"name\" -> \"Voyager 1\", \"on\" -> DateObject[{2027, 1, 1}], \"distance from the Sun\" -> Quantity[864/5, \"au\"], \"in km\" -> Quantity[25850000000, \"km\"], \"a radio signal needs\" -> Quantity[24, \"h\"], \"moves away with\" -> Quantity[169/10, \"km/s\"]}"), ("ProbeDistance[\"Voyager 2\", DateObject[{2050, 1, 1}]]", "refused December 2029")]),
    Entry::planned("StationPlace[] -> Any", "where the International Space Station is now. It goes round the Earth in about 90 minutes, about 400 km up; its path changes too often to be worked out ahead, and this program asks no server. NASA shows it on spotthestation.nasa.gov")
        .ask(&["where is the (iss|international space station|space station) (now|right now|currently|today|at the moment|)", "(iss|space station) (position|location|tracker|now)", "current position of the iss", "track the iss"]),
    Entry::run("LaunchesIn[year: YearNumber = DateObject[\"Today\"]] -> Integer", "how many rockets were sent to orbit in a year", Sourced, flights::launches).cite(FLOWN)
        .ask(&["(number of|how many) (rocket launches|orbital launches|space launches|launches into space|launches to orbit|rockets launched|rockets were launched|rocket launches were there|orbital launches were there|space launches were there) & [in] {year}", "(number of|how many) (rocket launches|orbital launches|space launches|launches into space|launches to orbit|rockets launched|rockets were launched|rocket launches were there|orbital launches were there|space launches were there)", "(rocket launches|orbital launches|space launches) & [in] {year}", "(rocket launches|orbital launches|space launches)"]).cards(&[("Year by year", "LaunchesPlot[]")])
        .examples(&[("how many rocket launches in 2024", "262"), ("LaunchesIn[1950]", "refused 1957 to 2026")]),
    Entry::run("LaunchesPlot[] -> Picture", "rockets sent to orbit in each year since 1957", Sourced, flights::launch_plot).cite(FLOWN)
        .ask(&["(plot|graph|chart|graph of|chart of|draw) (rocket launches|orbital launches|space launches|launches) (per year|by year|over time|over the years|each year)", "(rocket launches|orbital launches|space launches) (per year|by year|over time|over the years)"])
        .examples(&[("Head[LaunchesPlot[]]", "ListLinePlot"), ("LaunchesPlot[][[1, 1]]", "{1957, 3}")]),
    Entry::run("MoonWalkers[] -> List", "the people who have walked on the Moon", Sourced, flights::walkers).cite(FLOWN)
        .ask(&["who (walked|has walked|have walked|was|went|landed|has been|stepped) on the moon", "(people|astronauts|men|list of people|list of astronauts|names of astronauts) (who|that|) (walked|have walked|were|have been|landed) on the moon", "moonwalkers", "moon walkers", "(first|the first) (people|men|humans|astronauts|two people|two men) on the moon", "who were the first (people|men|humans|astronauts) on the moon"])
        .examples(&[("MoonWalkers[][[1]]", "\"Neil Armstrong\" -> \"Apollo 11, July 1969\""), ("Length[MoonWalkers[]]", "12")]),
    Entry::run("MoonWalkerCount[] -> Integer", "how many people have walked on the Moon", Sourced, flights::walker_count).cite(FLOWN)
        .ask(&["how many (people|men|humans|astronauts|persons) (have|) (walked|been|landed|stepped|were|set foot) on the moon", "number of people who (walked|have walked|have been) on the moon"]).cards(&[("Who they were", "MoonWalkers[]")])
        .examples(&[("how many people have walked on the moon", "12")]),
    Entry::run("MoonWalker[place: Integer] -> Text", "who was the first, second or last to walk on the Moon", Sourced, flights::walker).read_off().cite(FLOWN)
        .ask(&[])
        .examples(&[("MoonWalker[3]", "\"Pete Conrad\""), ("MoonWalker[13]", "refused Twelve people")]),
    Entry::means("SecondOnMoon[] -> Text", "the second person on the Moon", "MoonWalker[2]")
        .ask(&["(second|the second|2nd|the 2nd) (man|person|human|astronaut) (on|to walk on|to step on|to set foot on|who walked on) the moon", "who was the (second|2nd) (man|person|human|astronaut) (on|to walk on|to step on|to set foot on) the moon", "who was the second on the moon", "who was second on the moon"])
        .examples(&[("who was the second man on the moon", "\"Buzz Aldrin\"")]),
    Entry::means("LastOnMoon[] -> Text", "the last person who stepped on the Moon", "MoonWalker[-1]")
        .ask(&["(last|the last) (man|person|human|astronaut) (on|to walk on|to step on|to set foot on|who walked on) the moon", "who was the last (man|person|human|astronaut) (on|to walk on|to step on|to set foot on) the moon", "who was the last on the moon", "who was last on the moon"])
        .examples(&[("who was the last man on the moon", "\"Harrison Schmitt\"")]),
    Entry::run("MoonLanding[] -> DateObject", "when people first landed on the Moon", Sourced, flights::first_landing).cite(FLOWN)
        .ask(&["when was the (moon landing|first moon landing|first manned moon landing|landing on the moon)", "(moon landing|first moon landing|moon landing date|date of the moon landing|date of the first moon landing)", "when did (man|people|humans|we|astronauts|men|neil armstrong|the us|apollo 11|the americans) (first|) (land|walk|step|set foot|arrive|get) on the moon", "what year was the moon landing", "when did (man|people|humans|we) first land on the moon"])
        .examples(&[("when was the first moon landing", "DateObject[{1969, 7, 20}]")]),
    Entry::run("FlightTime[goal: TripGoal] -> Time", "how long a flight to the Moon or to a planet takes", Sourced, flights::trip).cite(SHEETS)
        .ask(&["flight time to {goal}", "time to {goal}", "how long to {goal}", "how long (does it take|would it take|will it take|do you need|is the flight|is the trip|is a flight|is a trip|is the journey|to|does a flight take|does the trip take) [to] (get|fly|travel|go|reach|get there|) [to] {goal}", "(flight time|travel time|time to get|time to travel|time to fly|trip|journey time|travel time from earth) to {goal}"])
        .examples(&[("how long does it take to get to mars", "Quantity[259, \"days\"]"), ("how long does it take to get to the moon", "Quantity[3, \"days\"]")]),
    // ---------- sizes ----------
    Entry::run("FitInside[small: SpaceBall, large: SpaceBall] -> Number", "how many of one ball in space would fill another one", Sourced, flights::fill).cite(SHEETS)
        .ask(&["how many {small} fit in {large}", "how many {small} (fit|would fit|can fit|could fit|go|can you fit|will fit) (in|into|inside|inside of|in to) {large}", "how many {small} (does it take|would it take|are needed) to fill {large}", "how many times does {small} fit (into|in|inside) {large}"]).cards(&[("To scale", "SizePicture[small, large]")])
        .examples(&[("how many earths fit in the sun", "1300000"), ("how many moons fit inside the earth", "493/10"), ("FitInside[\"Sun\", \"Earth\"]", "refused is larger than")]),
    Entry::run("SizeAgainst[one: SpaceBall, other: SpaceBall] -> List", "the sizes of two bodies in space beside each other", Sourced, flights::compare).cite(SHEETS)
        .ask(&["size of {one} compared to {other}", "(size of|size comparison of|size comparison|compare the size of|compare the sizes of|compare) {one} (and|vs|versus|with|to|compared to|compared with|against|or) {other}", "how (big|large) is {one} (compared to|compared with|against|next to|in comparison to) {other}", "how much (bigger|larger) is {one} than {other}", "how many times (bigger|larger) is {one} than {other}", "which is (bigger|larger) {one} or {other}", "is {one} (bigger|larger|smaller) than {other}"]).cards(&[("To scale", "SizePicture[one, other]")])
        .examples(&[("how big is titan compared to mercury", "{\"diameter of Titan\" -> Quantity[5150, \"km\"], \"diameter of Mercury\" -> Quantity[4879, \"km\"], \"times as wide\" -> 53/50, \"times the volume\" -> 59/50}")]),
    Entry::run("SizePicture[one: SpaceBall, other: SpaceBall] -> Picture", "two bodies in space beside each other, to scale", Sourced, flights::picture).cite(SHEETS)
        .ask(&["(draw|show|picture of|show me) {one} (and|vs|versus|next to|beside|with) {other} (to scale|size|)", "(draw|show|show me) the (size|sizes) of {one} (and|vs|versus|compared to|next to) {other}"])
        .examples(&[("Head[SizePicture[\"Moon\", \"Earth\"]]", "Graphics"), ("SizePicture[\"Moon\", \"Earth\"][[1, 5, 1]]", "0.3"), ("SizePicture[\"Ceres\", \"Sun\"]", "refused too small to see")]),
    // ---------- rockets and orbits ----------
    Entry::relation("RocketSpeedOf[exhaust: Speed, ratio: Number] -> Speed", "how much faster a rocket gets, from the ratio of its mass with and without fuel", "exhaust Log[ratio]").letters(&[("exhaust", "exhaust speed|exhaust velocity"), ("ratio", "mass ratio")]).cite("Tsiolkovsky, 1903; OpenStax, College Physics 2e, 8.7").valid(&["ratio > 1"]).units(&["km/s"]).taken("Without gravity and air, which cost a rocket from the ground about 1.5 to 2 km/s.")
        .ask(&["rocket speed|rocket|delta-v|delta v|rocket equation|speed of a rocket", "(rocket|delta v|delta-v) (exhaust speed|exhaust velocity|exhaust) {exhaust} [and] mass ratio {ratio}", "rocket {exhaust} exhaust (velocity|speed|) [and] mass ratio {ratio}"])
        .examples(&[("rocket with exhaust speed 3 km/s and mass ratio 5", "Quantity[3*Log[5], \"km/s\"]")]),
    Entry::relation("ExhaustSpeed[impulse: Time] -> Speed", "how fast the gas leaves a rocket, from its specific impulse", "impulse Quantity[980665/100000, \"m/s^2\"]").letters(&[("impulse", "specific impulse|isp")]).cite("NASA Glenn Research Center, Specific Impulse: g0 = 9.80665 m/s^2")
        .ask(&["exhaust speed|exhaust velocity", "(exhaust speed|exhaust velocity|exhaust speed of a rocket) (for|with|at|from) [a] (specific impulse|isp) [of] {impulse}", "(specific impulse|isp) [of] {impulse} (to|in|as) (exhaust speed|exhaust velocity)"])
        .examples(&[("exhaust velocity for a specific impulse of 311 s", "Quantity[60997363/20000, \"m/s\"]")]),
    Entry::run("HohmannTransfer[from: Length, to: Length] -> List", "how to get from one orbit round the Earth to another with the least fuel", Machine, flights::hohmann).cite(BATE)
        .ask(&["(hohmann transfer|hohmann|hohmann transfer orbit|orbit transfer|transfer orbit|orbital transfer) from {from} to {to}"])
        .examples(&[("hohmann transfer from 300 km to 35786 km", "{\"first burn\" -> Quantity[1213/500, \"km/s\"], \"second burn\" -> Quantity[1467/1000, \"km/s\"], \"together\" -> Quantity[3893/1000, \"km/s\"], \"time between them\" -> Quantity[132/25, \"h\"]}"), ("HohmannTransfer[Quantity[50, \"km\"], Quantity[400, \"km\"]]", "refused the air stops")]),
    Entry::run("GeostationaryOrbit[] -> List", "the orbit in which a satellite stands still above one place", Machine, flights::geostationary).cite(BATE)
        .ask(&["(geostationary|geosynchronous) (orbit|satellite|satellites)", "what is a geostationary (orbit|satellite)"])
        .examples(&[("geostationary orbit", "{\"height\" -> Quantity[35786, \"km\"], \"from the middle of the Earth\" -> Quantity[42164, \"km\"], \"speed\" -> Quantity[123/40, \"km/s\"], \"one round\" -> \"23 h 56 min 4 s\"}")]),
    // ---------- light of the stars ----------
    Entry::run("AbsoluteMagnitude[seen: Number, distance: Length] -> Number", "how bright a star would look from 10 parsecs away", Machine, things::absolute).cite(LIGHT)
        .ask(&["absolute magnitude (of a star|) (with|for|from|of|) [an] (apparent magnitude|magnitude|) [of] {seen} (at|and|in|) [a] (distance of|distance|) {distance}"])
        .examples(&[("absolute magnitude of a star with apparent magnitude 5 at a distance of 100 pc", "0"), ("AbsoluteMagnitude[-145/100, Quantity[86/10, \"ly\"]]", "36/25")]),
    Entry::relation("ModulusDistance[seen: Number, absolute: Number] -> Length", "how far a star is, from how bright it looks and how bright it is", "Quantity[10, \"pc\"] 10^((seen - absolute)/5)").letters(&[("seen", "apparent magnitude"), ("absolute", "absolute magnitude")]).cite(LIGHT).units(&["pc", "ly"])
        .ask(&["distance of a star|distance modulus|star distance", "distance modulus {seen} [and] {absolute}"])
        .examples(&[("distance of a star with apparent magnitude 10 and absolute magnitude 5", "Quantity[100, \"pc\"]")]),
    Entry::relation("TimesBrighter[bright: Number, faint: Number] -> Number", "how many times brighter one magnitude is than another", "100^((faint - bright)/5)").letters(&[("bright", "brighter magnitude"), ("faint", "fainter magnitude")]).cite(LIGHT)
        .ask(&["brightness ratio of two stars|magnitude ratio", "how (many times|much) brighter is (a star of|) magnitude {bright} than (a star of|) magnitude {faint}", "how (many times|much) brighter is magnitude {bright} than {faint}", "brightness ratio of (magnitude|magnitudes) {bright} and [magnitude] {faint}"])
        .examples(&[("how much brighter is magnitude 1 than magnitude 6", "100")]),
    Entry::relation("MagnitudeStep[difference: Number] -> Number", "how many times brighter a star is for a difference in magnitude", "100^(difference/5)").letters(&[("difference", "difference in magnitude|magnitude difference|difference of magnitudes")]).cite(LIGHT)
        .ask(&["(magnitude difference|difference in magnitude|difference of magnitudes|difference in magnitudes) (of|) {difference} (how many times brighter|in brightness|brightness ratio|as a ratio|how much brighter|)", "how (many times|much) brighter (is|for) [a] (magnitude difference|difference in magnitude|difference) of {difference} [magnitudes]"])
        .examples(&[("magnitude difference of 5 how many times brighter", "100"), ("MagnitudeStep[10]", "10000")]),
    Entry::relation("LineRedshift[observed: Length, emitted: Length] -> Number", "the redshift of a spectral line, from its wavelength here and at the source", "observed/emitted - 1").letters(&[("observed", "observed wavelength"), ("emitted", "emitted wavelength|rest wavelength")]).cite("OpenStax, Astronomy 2e, 5.6 and 26.5").valid(&["observed > Quantity[0, \"m\"]", "emitted > Quantity[0, \"m\"]"]).taken("Below zero it is a blueshift: the source comes nearer.")
        .ask(&["redshift of a line|redshift of a spectral line", "redshift (of|for|from) [a line] [(at|of|from)] {emitted} (observed at|seen at|observed as|measured at|shifted to) {observed}", "redshift (of|for) [an] observed [wavelength] {observed} [and] (emitted|rest) [wavelength] {emitted}"])
        .examples(&[("redshift of 500 nm observed at 600 nm", "1/5"), ("LineRedshift[Quantity[656, \"nm\"], Quantity[656, \"nm\"]]", "0")]),
    Entry::relation("ParallaxDistance[angle: Angle] -> Length", "how far a star is, from how much it seems to move as the Earth goes round the Sun", "Quantity[1, \"pc\"] Quantity[1, \"arcsec\"]/angle").letters(&[("angle", "parallax|parallax angle")]).cite(LIGHT).valid(&["angle > Quantity[0, \"deg\"]"]).units(&["pc", "ly"])
        .ask(&["distance of a star|star distance|parallax distance", "(distance|how far is a star) (from|with|for) [a] parallax [of] {angle}", "parallax [of] {angle} (distance|to distance|in light years|to light years|to parsecs)", "parallax (of|) {angle}"])
        .examples(&[("distance of a star with a parallax of 0.1 arcsec", "Quantity[10, \"pc\"]")]),
    Entry::relation("StarPower[radius: Number, temperature: Temperature] -> Number", "how many times more light than the Sun a star gives, from its radius in Suns and its temperature", "radius^2 (temperature/Quantity[5772, \"K\"])^4").letters(&[("radius", "radius in Suns")]).cite("Stefan and Boltzmann, 1884; IAU 2015 Resolution B3: 5772 K for the Sun")
        .ask(&["luminosity of a star|star luminosity|light of a star", "luminosity of a star with (radius|a radius of) {radius} and (temperature|a temperature of|) {temperature}"])
        .examples(&[("StarPower[2, Quantity[5772, \"K\"]]", "4")]),
    // ---------- not yet ----------
    Entry::planned("SatellitesUp[] -> Integer", "how many satellites go round the Earth now").ask(&["(how many satellites are|number of satellites|satellites) (in orbit|in space|orbiting the earth|around the earth|orbiting earth)", "how many satellites are there", "how many starlink satellites are there"]),
    Entry::planned("LaunchesToCome[] -> List", "the rockets that will be launched next").ask(&["(next rocket launch|when does the next rocket launch|when is the next launch|upcoming launches|upcoming rocket launches|when is the next rocket launch|next spacex launch|rocket launches this week|next launch)"]),
    Entry::planned("PeopleInSpace[] -> List", "who is in space at this moment").ask(&["(how many people are in space|who is in space|people in space|astronauts in space|who is on the iss|how many people are on the iss|how many people have been in space|how many people have been to space) (now|right now|currently|today|)"]),
];
