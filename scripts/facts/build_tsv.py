#!/usr/bin/env python3
"""Turn raw downloads into the reviewed tables in crates/quod-facts/data.

  python3 -I scripts/facts/build_tsv.py RAW_DIR crates/quod-facts/data

RAW_DIR holds what fetch.sh downloaded. Standard
library only. The tables written here are what pack.py packs; read them in
review, they are plain tab-separated text.
"""
import collections, csv, html, json, os, re, sys, zipfile
from decimal import Decimal as D

raw, out = sys.argv[1], sys.argv[2]


def cells(name):
    t = html.unescape(open(f"{raw}/{name}", encoding="utf-8", errors="replace").read())
    for tr in re.findall("(?s)<tr.*?</tr>", t):
        yield [re.sub(r"\s+", " ", re.sub("<[^>]+>", "", x)).strip()
               for x in re.findall("(?s)<t[dh][ >].*?</t[dh]>", tr)]


def plain(d):
    s = format(D(d), "f")
    return s.rstrip("0").rstrip(".") if "." in s else s


def write(name, head, rows):
    with open(f"{out}/{name}", "w", encoding="utf-8") as f:
        f.write("#" + "\t".join(head) + "\n")
        for r in rows:
            r = [str(x) for x in r]
            assert len(r) == len(head) and not any("\t" in x or "\n" in x for x in r), r
            f.write("\t".join(r) + "\n")
    print(name, len(rows), os.path.getsize(f"{out}/{name}"))


# ---------------------------------------------------------------- elements

NOBLE = [("He", 2), ("Ne", 10), ("Ar", 18), ("Kr", 36), ("Xe", 54), ("Rn", 86)]
SUP = str.maketrans("⁰¹²³⁴⁵⁶⁷⁸⁹", "0123456789")
ORDER = {k: i for i, k in enumerate("spdf")}


def config(s):
    """Same subshells, written in one order: by n, then l."""
    s = s.translate(SUP)
    core = re.match(r"\[(\w+)\]", s)
    sh = re.findall(r"(\d)([spdf])(\d+)", s)
    n = sum(int(x[2]) for x in sh) + (dict(NOBLE)[core[1]] if core else 0)
    sh.sort(key=lambda x: (x[0], ORDER[x[1]]))
    return n, ((core[0] + " ") if core else "") + " ".join(a + b + c for a, b, c in sh)


def group_period(z):
    period = next(i + 1 for i, (_, n) in enumerate(NOBLE + [("Og", 118)]) if z <= n)
    start = [0, 2, 10, 18, 36, 54, 86][period - 1]
    k = z - start
    if z == 1: return 1, 1, "s"
    if z == 2: return 18, 1, "s"
    if period <= 3: return (k, period, "s") if k <= 2 else (k + 10, period, "p")
    if period <= 5: return k, period, "s" if k <= 2 else "d" if k <= 12 else "p"
    if k <= 2: return k, period, "s"
    if k <= 17: return "", period, "f"      # La-Lu, Ac-Lr: group 3 is disputed
    return k - 14, period, "d" if k <= 26 else "p"


# Entries that are plainly a slip in the source, dropped by hand.
REJECT = {("bp", 47, "961.78"): "that is silver's melting point",
          ("en", 2, "4.5"): "helium forms no bonds Pauling's scale could be measured from; this is from another scale"}
# Old money: the rate is in a currency since replaced, so it can't be labelled with today's.
OLD_MONEY = {("PA.NUS.FCRF", "TM"): "the old manat, 5000 of today's"}

# GeoNames entries that are out of date or count a border twice, corrected by hand.
# Wikidata and the European Central Bank date the euro in Bulgaria to 2026-01-01.
MONEY = {"BG": ("EUR", "Euro")}
NEIGHBOURS = {  # -: not a border of the two as listed here, +: one GeoNames leaves out
    "AL": "-RS", "RS": "-AL",           # that border is Kosovo's, which has its own entry
    "CU": "-US", "US": "-CU",           # only the fence of the Guantanamo Bay naval base, on Cuban land
    "BW": "+ZM", "ZM": "+BW",           # about 150 m at Kazungula
    "CN": "+HK +MO", "HK": "+CN", "MO": "+CN",
}


def wikidata_quantity(name):
    unit = {"Q25267": "C", "Q42289": "F", "Q11579": "K", "Q13147228": "g/cm3", "Q844211": "kg/m3", "Q199": ""}
    best = collections.defaultdict(list)
    for r in csv.DictReader(open(f"{raw}/elq_{name}.csv")):
        rank = r["rank"].split("#")[1]
        if rank == "DeprecatedRank": continue
        z, a, u = int(float(r["z"])), D(r["amt"]), unit[r["unit"].split("/")[-1]]
        if (name, z, plain(a)) in REJECT: continue
        phase = {"Q11432": "gas", "Q11435": "liquid", "Q11438": "solid"}.get(r["phase"].split("/")[-1], "")
        if u == "C": a += D("273.15")
        if u == "F": a = ((a - 32) * 5 / 9 + D("273.15")).quantize(D("0.1"))
        if u == "kg/m3":
            # solids listed in kg/m3 there are low-temperature crystal data, not the everyday value
            if phase != "gas" or a > 20: continue
            a /= 1000
        # Celsius or kelvin before Fahrenheit, preferred before normal
        best[z].append(((u == "F") + 2 * (rank != "PreferredRank"), a, r["temp"], phase, u))
    return best


def elements():
    ci = {int(c[0]): c for c in cells("ciaaw.html") if len(c) >= 4 and c[0].isdigit()}
    ab = {int(c[0]): c for c in cells("ciaaw_abr.html") if len(c) >= 4 and c[0].isdigit()}
    pc = {int(r["AtomicNumber"]): r for r in csv.DictReader(open(f"{raw}/pubchem.csv"))}
    wd = {}
    for r in csv.DictReader(open(f"{raw}/el_basic.csv")):
        n, c = config(r["conf"])
        z = int(float(r["z"]))
        if n != z: print("config electron count", z, r["conf"]); continue
        if "[" in c or z < 3: wd[z] = (r["eLabel"], c)
    q = {k: wikidata_quantity(k) for k in ("density", "mp", "bp", "en")}
    rows = []
    for z in range(1, 119):
        p = pc[z]
        sq = lambda s: re.sub(r"\s", "", s)
        w = sq(ci[z][3])
        w = "" if w == "—" else w
        a = sq(ab[z][3]).replace("±", "+-") if w else ""
        assert ci[z][1] == ab[z][1] == p["Symbol"], z
        g, per, blk = group_period(z)
        def pick(k):
            v = sorted(q[k].get(z, []), key=lambda x: x[0])
            if not v: return ""
            if k == "density":
                return "|".join(plain(x[1]) + ("@" + x[3] if x[3] else "") for x in v)
            return plain(v[0][1])
        state = p["StandardState"].lower().replace("expected to be a ", "expected ")
        num = lambda k: plain(p[k]) if p[k] else ""
        rows.append([z, p["Symbol"], ci[z][2], g, per, blk, p["GroupBlock"].lower(), state, w, a,
                     "" if w else round(D(p["AtomicWeight"])), wd[z][1], pick("en"), num("Electronegativity"),
                     pick("mp"), num("MeltingPoint"), pick("bp"), num("BoilingPoint"),
                     pick("density"), num("Density"), p["YearDiscovered"].lower()])
        n, c = config(p["ElectronConfiguration"].replace("(", "").split("calc")[0].split("pred")[0])
        if c != wd[z][1] and "[" in c: print("config differs", z, p["Symbol"], c, "/", wd[z][1])
        for i, k in ((12, "en"), (14, "mp"), (16, "bp")):
            a_, b_ = rows[-1][i], rows[-1][i + 1]
            if a_ and b_ and abs(D(a_) / D(b_) - 1) > D("0.05"): print(k, "differs", p["Symbol"], a_, b_)
        a_, b_ = rows[-1][18], rows[-1][19]
        if a_ and b_:
            x = [D(v.split("@")[0]) for v in a_.split("|")]
            if max(abs(v / D(b_) - 1) for v in x) > D("0.05"): print("density differs", p["Symbol"], a_, b_)
    write("elements.tsv", "z symbol name group period block category state weight abridged mass_number config "
          "en_wikidata en_pubchem mp_wikidata mp_pubchem bp_wikidata bp_pubchem density_wikidata density_pubchem discovered".split(), rows)


# ---------------------------------------------------------------- planets

def planets():
    """body, property, source, value with uncertainty, unit"""
    rows = []
    prop = ["equatorial radius", "mean radius", "mass", "density", "rotation period", "orbital period",
            None, "albedo", "gravity", "escape velocity"]
    unit = ["km", "km", "kg", "g/cm^3", "d", "yr", None, "", "m/s^2", "km/s"]
    for c in cells("jpl_phys.html"):
        if len(c) < 11 or c[0] in ("", "Planet", "Dwarf Planet") or not re.search(r"\[", c[1]): continue
        exp = 18 if c[0] in ("Ceres", "Pluto", "Eris", "Makemake", "Haumea") else 24   # the dwarf-planet table is in 10^18 kg
        for i, p in enumerate(prop):
            m = re.match(r"(-?[\d.]+) ?\[ ?\S+ ?\] ?(?:±([\d.]+))?", c[i + 1])
            if not p or not m: continue
            v = m[1] + (f"+-{m[2]}" if m[2] else "") + (f"e{exp}" if p == "mass" else "")
            rows.append([c[0], p, "jpl", v, unit[i]])
    for c in cells("jpl_sats.html"):
        if len(c) == 6 and c[1] in ("Moon Io Europa Ganymede Callisto Titan Enceladus Mimas Rhea Dione Tethys Iapetus Triton Titania "
                                    "Oberon Umbriel Ariel Miranda Charon Phobos Deimos").split():
            for i, p, u in ((3, "gm", "km^3/s^2"), (4, "mean radius", "km"), (5, "density", "g/cm^3")):
                v, sd = c[i].split()[:2]
                rows.append([c[1], p, "jplsat", f"{v}+-{sd}", u])
            rows.append([c[1], "parent", "jplsat", c[0], ""])
    body = "Mercury Venus Earth Moon Mars Jupiter Saturn Uranus Neptune Pluto".split()
    ns = {"Mass": ("mass", "e24", "kg"), "Diameter": ("diameter", "", "km"), "Density": ("density", "/1000", "g/cm^3"),
          "Gravity": ("gravity", "", "m/s^2"), "Escape Velocity": ("escape velocity", "", "km/s"),
          "Length of Day": ("length of day", "", "h"), "Rotation Period": ("rotation period", "", "h"),
          "Distance from Sun": ("distance from the sun", "e6", "km"), "Perihelion": ("perihelion", "e6", "km"),
          "Aphelion": ("aphelion", "e6", "km"), "Orbital Period": ("orbital period", "", "d"),
          "Orbital Velocity": ("orbital velocity", "", "km/s"), "Orbital Inclination": ("orbital inclination", "", "deg"),
          "Orbital Eccentricity": ("orbital eccentricity", "", ""), "Obliquity to Orbit": ("axial tilt", "", "deg"),
          "Mean Temperature": ("mean temperature", "", "degC"), "Surface Pressure": ("surface pressure", "", "bar"),
          "Number of Moons": ("number of moons", "", "")}
    for c in cells("nssdc.html"):
        if len(c) != 11: continue
        k = next((k for k in ns if c[0].startswith(k)), None)
        if not k: continue
        p, e, u = ns[k]
        for b, v in zip(body, c[1:]):
            v = v.replace(",", "").replace("*", "")
            if not re.fullmatch(r"-?[\d.]+", v): continue
            if b == "Moon" and p in ("distance from the sun", "perihelion", "aphelion"):
                p2 = {"distance from the sun": "distance from the earth", "perihelion": "perigee", "aphelion": "apogee"}[p]
            else: p2 = p
            v = plain(D(v) / 1000) if e == "/1000" else v + e
            # the Moon's own fact sheet gives one digit more
            v = {"mass": "0.07346e24", "distance from the earth": "0.3844e6", "perigee": "0.3633e6", "apogee": "0.4055e6"}.get(p2, v) if b == "Moon" else v
            rows.append([b, p2, "nssdc", v, u])
    for p, v, u in [("mass", "1988400e24", "kg"), ("mean radius", "695700", "km"), ("density", "1.408", "g/cm^3"),
                    ("gravity", "274.0", "m/s^2"), ("escape velocity", "617.6", "km/s"), ("luminosity", "382.8e24", "W"),
                    ("effective temperature", "5772", "K"), ("rotation period", "609.12", "h"),
                    ("distance from the earth", "149.6e6", "km")]:
        rows.append(["Sun", p, "nssdc", v, u])
    rows.append(["Sun", "gm", "jplastro", "1.32712440041279419e11", "km^3/s^2"])
    write("planets.tsv", "body property source value unit".split(), rows)


# ---------------------------------------------------------------- countries

ALIAS = {
    "US": "usa|us|u.s.|u.s.a.|america|united states of america|the states", "GB": "uk|u.k.|britain|great britain|united kingdom of great britain and northern ireland",
    "AE": "uae|emirates", "CZ": "czech republic", "CI": "cote d'ivoire|côte d'ivoire", "CV": "cape verde", "KR": "republic of korea|korea south|s korea",
    "KP": "dprk|democratic people's republic of korea|korea north|n korea", "CD": "dr congo|drc|congo kinshasa|congo-kinshasa|congo democratic republic|zaire",
    "CG": "congo brazzaville|congo-brazzaville|congo republic", "CN": "prc|people's republic of china|mainland china", "TW": "republic of china|roc|chinese taipei",
    "RU": "russian federation", "MK": "macedonia", "MM": "burma", "SZ": "swaziland", "NL": "netherlands|holland|kingdom of the netherlands", "TL": "east timor|timor-leste",
    "TR": "türkiye|turkiye", "VA": "vatican|vatican city|holy see|vatican city state", "PS": "palestine|state of palestine|west bank and gaza", "BA": "bosnia|bosnia herzegovina|bosnia & herzegovina",
    "TT": "trinidad", "AG": "antigua", "KN": "st kitts and nevis|saint kitts|st kitts", "LC": "st lucia", "VC": "st vincent and the grenadines|st vincent|saint vincent",
    "ST": "são tomé and príncipe|sao tome", "BN": "brunei darussalam", "LA": "lao pdr|lao", "SY": "syrian arab republic", "IR": "islamic republic of iran|persia",
    "VN": "viet nam", "GM": "the gambia", "BS": "the bahamas", "FM": "federated states of micronesia", "MO": "macau", "HK": "hong kong sar", "CW": "curaçao", "RE": "réunion",
    "AX": "åland|aland|åland islands", "BL": "saint barthélemy|st barthelemy|st barts", "BQ": "caribbean netherlands|bonaire", "CC": "keeling islands|cocos keeling islands", "FK": "falklands|malvinas",
    "FO": "faeroe islands|faroes", "MF": "st martin", "SX": "st maarten", "SH": "st helena", "PM": "st pierre and miquelon", "VI": "us virgin islands|virgin islands",
    "VG": "bvi", "PG": "png", "SA": "saudi", "ZA": "rsa", "NZ": "aotearoa", "GR": "hellas", "IE": "republic of ireland|eire", "MD": "republic of moldova", "BY": "byelorussia",
    "KH": "kampuchea", "LK": "ceylon", "BF": "upper volta", "ZW": "rhodesia", "TZ": "united republic of tanzania", "BO": "plurinational state of bolivia", "VE": "bolivarian republic of venezuela",
    "PN": "pitcairn islands", "SJ": "svalbard", "GE": "republic of georgia", "SR": "surinam", "KG": "kyrgyz republic", "SK": "slovak republic", "EG": "arab republic of egypt",
    "YE": "republic of yemen", "XK": "kosova", "CF": "central africa", "TC": "turks and caicos", "MP": "northern marianas", "WS": "western samoa", "SS": "s sudan",
}
RENAME = {"NL": "Netherlands", "TL": "Timor-Leste", "PS": "Palestine", "VA": "Vatican City", "ST": "São Tomé and Príncipe",
          "BQ": "Bonaire, Saint Eustatius and Saba", "RE": "Réunion", "CW": "Curaçao", "AX": "Åland Islands", "BL": "Saint Barthélemy"}
CONT = {"AF": "Africa", "AS": "Asia", "EU": "Europe", "NA": "North America", "SA": "South America", "OC": "Oceania", "AN": "Antarctica"}
LANG = ("en English|fr French|es Spanish|pt Portuguese|de German|ar Arabic|ru Russian|zh Chinese|it Italian|nl Dutch|sv Swedish|fi Finnish|da Danish|no Norwegian|nb Norwegian Bokmal|nn Norwegian Nynorsk|"
        "is Icelandic|pl Polish|cs Czech|sk Slovak|hu Hungarian|ro Romanian|bg Bulgarian|el Greek|tr Turkish|he Hebrew|fa Persian|ur Urdu|hi Hindi|bn Bengali|ja Japanese|ko Korean|vi Vietnamese|th Thai|id Indonesian|"
        "ms Malay|tl Tagalog|sw Swahili|am Amharic|so Somali|uk Ukrainian|be Belarusian|lt Lithuanian|lv Latvian|et Estonian|sl Slovenian|hr Croatian|sr Serbian|bs Bosnian|mk Macedonian|sq Albanian|hy Armenian|"
        "ka Georgian|az Azerbaijani|kk Kazakh|ky Kyrgyz|uz Uzbek|tg Tajik|tk Turkmen|mn Mongolian|ps Pashto|ne Nepali|si Sinhala|ta Tamil|km Khmer|lo Lao|my Burmese|dz Dzongkha|dv Dhivehi|mt Maltese|lb Luxembourgish|"
        "ca Catalan|ga Irish|af Afrikaans|zu Zulu|xh Xhosa|st Sotho|tn Tswana|sn Shona|rw Kinyarwanda|rn Kirundi|mg Malagasy|ny Chichewa|ti Tigrinya|ku Kurdish|ht Haitian Creole|mi Maori|sm Samoan|to Tongan|fj Fijian|"
        "gn Guarani|qu Quechua|ay Aymara|la Latin|fo Faroese|kl Greenlandic|ss Swati|cnr Montenegrin|bi Bislama|na Nauruan|mh Marshallese|niu Niuean|tvl Tuvaluan|tkl Tokelauan|sg Sango|fil Filipino|gil Gilbertese|pau Palauan|tpi Tok Pisin|ch Chamorro|pap Papiamento|nr Southern Ndebele|nso Northern Sotho|ts Tsonga|ve Venda|"
        "mos Mossi|rom Romani|rmm Romani|iu Inuktitut|ln Lingala|ktu Kituba|kg Kongo|lua Luba-Lulua|rm Romansh|yue Cantonese|wuu Wu Chinese|dta Daur|ug Uyghur|za Zhuang|aa Afar|mey Hassaniya Arabic|"
        "tig Tigre|kun Kunama|gl Galician|eu Basque|oc Occitan|om Oromo|sid Sidamo|smn Inari Sami|chk Chuukese|pon Pohnpeian|yap Yapese|kos Kosraean|uli Ulithian|woe Woleaian|nkr Nukuoro|"
        "kpg Kapingamarangi|frp Arpitan|br Breton|co Corsican|cy Welsh|gd Scottish Gaelic|nrf Norman|ak Akan|ee Ewe|tw Twi|mnk Mandinka|wof Gambian Wolof|wo Wolof|ff Fula|pov Guinea-Bissau Creole|"
        "cab Garifuna|miq Miskito|jv Javanese|gv Manx|te Telugu|mr Marathi|gu Gujarati|kn Kannada|ml Malayalam|or Odia|pa Punjabi|as Assamese|bh Bihari languages|sat Santali|ks Kashmiri|sd Sindhi|"
        "kok Konkani|doi Dogri|mni Manipuri|sit other Sino-Tibetan languages|sa Sanskrit|lus Mizo|inc other Indic languages|sc Sardinian|ber Berber languages|gag Gagauz|bm Bambara|fuc Pulaar|snk Soninke|"
        "bho Bhojpuri|yao Yao|tum Tumbuka|swk Malawi Sena|vmw Makhuwa|hz Herero|naq Khoekhoe|ha Hausa|kr Kanuri|dje Zarma|yo Yoruba|ig Igbo|fy West Frisian|se Northern Sami|sma Southern Sami|bal Balochi|"
        "ty Tahitian|ho Hiri Motu|meu Motu|ceb Cebuano|ilo Ilocano|hil Hiligaynon|war Waray|pam Kapampangan|bik Bikol|bcl Central Bikol|pag Pangasinan|mrw Maranao|tsg Tausug|mdh Maguindanao|cbk Chavacano|"
        "krj Kinaray-a|sgd Surigaonon|msb Masbatenyo|akl Aklanon|ibg Ibanag|yka Yakan|mta Cotabato Manobo|abx Inabaknon|brh Brahui|mwl Mirandese|sov Sonsorol|tox Tobian|tt Tatar|xal Kalmyk|"
        "cau other Caucasian languages|ady Adyghe|kv Komi|ce Chechen|tyv Tuvan|cv Chuvash|udm Udmurt|tut other Altaic languages|mns Mansi|bua Buryat|myv Erzya|mdf Moksha|chm Mari|ba Bashkir|inh Ingush|"
        "kbd Kabardian|krc Karachay-Balkar|av Avar|sah Yakut|nog Nogai|fia Nobiin|cmn Mandarin Chinese|sh Serbo-Croatian|men Mende|tem Temne|srn Sranan Tongo|hns Caribbean Hindustani|arc Aramaic|sre Sara|"
        "hna Mina|kbp Kabiye|dag Dagbani|tet Tetum|diq Zaza|nan Southern Min|hak Hakka|lg Luganda|haw Hawaiian|wls Wallisian|fud Futunan|bem Bemba|loz Lozi|lun Lunda|lue Luvale|toi Tonga of Zambia|"
        "nd Northern Ndebele")
LANG = dict(x.split(" ", 1) for x in LANG.split("|"))

IND = [  # code, key, name, unit, significant digits kept in the yearly history (0 = latest year only), finest decimal
    ("SP.POP.TOTL", 5, 0), ("NY.GDP.MKTP.CD", 4, 0), ("NY.GDP.PCAP.CD", 4, 0), ("NY.GDP.MKTP.PP.CD", 0, 0), ("NY.GDP.PCAP.PP.CD", 4, 0),
    ("NY.GNP.PCAP.CD", 0, 0), ("NY.GDP.MKTP.KD.ZG", 4, -1), ("SP.DYN.LE00.IN", 4, -2), ("SP.DYN.LE00.FE.IN", 0, 0), ("SP.DYN.LE00.MA.IN", 0, 0),
    ("SP.DYN.TFRT.IN", 3, -2), ("SP.DYN.CBRT.IN", 0, 0), ("SP.DYN.CDRT.IN", 0, 0), ("SH.DYN.MORT", 3, -1), ("SE.ADT.LITR.ZS", 0, 0),
    ("SP.URB.TOTL.IN.ZS", 3, -1), ("SL.UEM.TOTL.ZS", 3, -1), ("FP.CPI.TOTL.ZG", 4, -1), ("SI.POV.GINI", 0, 0), ("IT.NET.USER.ZS", 3, -1),
    ("EN.GHG.CO2.PC.CE.AR5", 3, -2), ("EG.ELC.ACCS.ZS", 0, 0), ("SH.XPD.CHEX.GD.ZS", 0, 0), ("AG.LND.TOTL.K2", 0, 0), ("AG.SRF.TOTL.K2", 0, 0),
    ("EN.POP.DNST", 0, 0), ("PA.NUS.FCRF", 0, 0),
]


def rounded(v, sig, emin):
    """v to `sig` significant digits, but never finer than 10^emin."""
    if v == 0: return D(0)
    e = max(v.adjusted() - sig + 1, emin)
    return v.quantize(D(1).scaleb(e))


def neighbours(iso, s):
    v = [x for x in s.split(",") if x]
    for e in NEIGHBOURS.get(iso, "").split():
        assert (e[1:] in v) == (e[0] == "-"), (iso, e)
        v.remove(e[1:]) if e[0] == "-" else v.append(e[1:])
    return "|".join(v)


def countries():
    geo = [l.rstrip("\n").split("\t") for l in open(f"{raw}/countryInfo.txt", encoding="utf-8") if l[0] != "#" and l.strip()]
    geo = [g for g in geo if g[0] not in ("CS", "AN")]
    caps, area, pop = collections.defaultdict(list), {}, {}
    for r in csv.DictReader(open(f"{raw}/c_cap.csv")):
        if r["end"] or r["rank"].endswith("Deprecated" + "Rank"): continue
        caps[r["iso"]].append((r["rank"].endswith("PreferredRank"), r["capL"], r["role"]))
    for r in csv.DictReader(open(f"{raw}/c_area.csv")):
        if r["part"] or r["rank"].endswith("DeprecatedRank"): continue
        area.setdefault(r["iso"], []).append((not r["rank"].endswith("PreferredRank"), D(r["a"]) / 10**6))
    for r in csv.DictReader(open(f"{raw}/c_pop.csv")):
        if r["t"][:4].isdigit() and (r["iso"] not in pop or r["t"][:4] > pop[r["iso"]][0]):
            pop[r["iso"]] = (r["t"][:4], int(float(r["p"])))
    rows = []
    for g in geo:
        iso = g[0]
        pref = [c for c in caps[iso] if c[0]] or caps[iso]
        wc = {}
        for _, n, role in pref: wc.setdefault(n, set()).update([role] if role else [])
        # without a preferred rank keep the roles; with one the capital is simply that city
        alone = len(wc) == 1
        wc = "|".join(n + ("" if alone or not r else "=" + "/".join(sorted(r))) for n, r in wc.items())
        langs = []
        for l in g[15].split(","):
            n = LANG.get(l.split("-")[0])
            # a language is a fact like the others: whoever adds a source with a new one names it
            if l and not n: raise SystemExit(f'no name for the language {l} of {iso}')
            if n and n not in langs: langs.append(n)
        a = min(area[iso])[1] if iso in area else ""
        p = pop.get(iso)
        rows.append([iso, g[1], RENAME.get(iso, g[4].strip()), ALIAS.get(iso, ""), CONT[g[8]], g[5], wc,
                     plain(g[6]) if g[6] and D(g[6]) else "", plain(round(a, 2)) if a else "", f"{p[1]}@{p[0]}" if p else "",
                     *MONEY.get(iso, g[10:12]), g[12].replace("+", ""), g[9], "|".join(langs), neighbours(iso, g[17])])
    rows.append(["1W", "WLD", "World", "the world|earth population|globe", "", "", "", "", "", "", "", "", "", "", "", ""])
    rows.append(["EU", "EUU", "European Union", "the eu|e.u.", "Europe", "", "", "", "", "", "", "", "", "", "", ""])
    write("countries.tsv", "iso2 iso3 name aliases continent capital_geonames capital_wikidata area_geonames area_wikidata "
          "population_wikidata currency currency_name phone tld languages neighbours".split(), rows)
    known = [r[0] for r in rows]
    latest, hist, unknown = [], [], set()
    for code, sig, emin in IND:
        s = collections.defaultdict(dict)
        for r in json.load(open(f"{raw}/wb_{code}.json"), parse_float=D, parse_int=D)[1]:
            if r["value"] is None: continue
            iso = r["country"]["id"]
            if iso in known: s[iso][int(r["date"])] = r["value"]
            else: unknown.add(r["country"]["value"])
        for iso in known:
            if iso not in s or (code, iso) in OLD_MONEY: continue
            y = max(s[iso])
            v = s[iso][y]
            v = rounded(v, 12 if v == int(v) else 7, -12)
            latest.append([code, iso, y, plain(v)])
            if sig:
                first = min(s[iso])
                hist.append([code, iso, first, " ".join(plain(rounded(s[iso][k], sig, emin)) if k in s[iso] else "." for k in range(first, y + 1))])
    write("latest.tsv", "indicator iso2 year value".split(), latest)
    write("history.tsv", "indicator iso2 first_year values".split(), hist)
    print("World Bank rows for groups we skip:", len(unknown), sorted(unknown)[:60])


def cities():
    """Cities of 100 000 people and more, and every national capital in the file."""
    rows, small = [], 0
    for l in zipfile.ZipFile(f"{raw}/cities15000.zip").read("cities15000.txt").decode().splitlines():
        c = l.split("\t")
        cap = c[7] == "PPLC"
        if c[7] in ("PPLX", "PPLH", "PPLQ", "PPLW") or (int(c[14]) < 100000 and not cap) or not int(c[14]): continue
        import unicodedata
        flat = "".join(x for x in unicodedata.normalize("NFKD", c[1]) if not unicodedata.combining(x))
        # the ASCII form is kept only when it isn't just the name without accents
        rows.append([c[1], c[2] if c[2] != flat else "", c[8], int(c[14]), f"{D(c[4]):.2f}", f"{D(c[5]):.2f}", "c" if cap else "", c[18][:4]])
    rows.sort(key=lambda r: (r[2], -r[3]))
    write("cities.tsv", "name ascii_name country population latitude longitude capital updated".split(), rows)


elements(); planets(); countries(); cities()
