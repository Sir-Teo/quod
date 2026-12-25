# Makes src/regions.names (names, read at once), src/regions.txt (figures, a pack) and src/shapes.txt (outlines, a pack).
#   python3 -I regions.py <folder with the downloads> <folder with Natural Earth> <src>
# regions.jsonl, labels.jsonl: Wikidata, by fetch.py (CC0 1.0). st.csv, sub.csv, gs.zip: US Census Bureau (public domain).
import collections, csv, io, json, math, re, sys, unicodedata, zipfile
dl, ne, out = sys.argv[1:4]
def fold(t): return ''.join(c for c in unicodedata.normalize('NFD', t) if not unicodedata.combining(c)).lower()
def lines(n): return [json.loads(l) for l in open(f'{dl}/{n}.jsonl', encoding='utf8')]
label = {o['q']: o['l'] or o['t'] for o in lines('labels')}
all_ = {o['q']: o for o in lines('regions')}
# Country: its item, letters, what a region is called, how many, words that are cut from the names, and the other sorts of region in it.
# The number is checked, so that a wrong list stops here.
C = [
 ('Q30', 'US', 'United States', 'state', 51, '', {'federal district': ['District of Columbia']}),
 ('Q16', 'CA', 'Canada', 'province', 13, '', {'territory': ['Yukon', 'Northwest Territories', 'Nunavut']}),
 ('Q408', 'AU', 'Australia', 'state', 8, '', {'territory': ['Northern Territory', 'Australian Capital Territory']}),
 ('Q145', 'GB', 'United Kingdom', 'country', 4, '', {}),
 ('Q183', 'DE', 'Germany', 'state', 16, '', {}),
 ('Q40', 'AT', 'Austria', 'state', 9, '', {}),
 ('Q39', 'CH', 'Switzerland', 'canton', 26, 'Canton of the |Canton of ', {}),
 ('Q142', 'FR', 'France', 'region', 18, '', {}),
 ('Q38', 'IT', 'Italy', 'region', 20, '', {}),
 ('Q29', 'ES', 'Spain', 'autonomous community', 19, '', {'autonomous city': ['Ceuta', 'Melilla']}),
 ('Q55', 'NL', 'Netherlands', 'province', 12, '', {}),
 ('Q36', 'PL', 'Poland', 'voivodeship', 16, ' Voivodeship', {}),
 ('Q213', 'CZ', 'Czech Republic', 'region', 14, ' Region', {'capital city': ['Prague']}),
 ('Q34', 'SE', 'Sweden', 'county', 21, ' County', {}),
 ('Q33', 'FI', 'Finland', 'region', 19, '', {}),
 ('Q28', 'HU', 'Hungary', 'county', 20, ' County', {'capital city': ['Budapest']}),
 ('Q218', 'RO', 'Romania', 'county', 42, ' County', {'capital city': ['Bucharest']}),
 ('Q219', 'BG', 'Bulgaria', 'province', 28, ' Province', {}),
 ('Q43', 'TR', 'Turkey', 'province', 81, ' Province', {}),
 ('Q668', 'IN', 'India', 'state', 36, '', {'union territory': ['Andaman and Nicobar Islands', 'Chandigarh', 'Dadra and Nagar Haveli and Daman and Diu', 'Delhi', 'Jammu and Kashmir', 'Ladakh', 'Lakshadweep', 'Puducherry']}),
 ('Q148', 'CN', 'China', 'province', 33, '', {'autonomous region': ['Inner Mongolia', 'Guangxi', 'Tibet Autonomous Region', 'Ningxia', 'Xinjiang'], 'municipality': ['Beijing', 'Tianjin', 'Shanghai', 'Chongqing'], 'special administrative region': ['Hong Kong', 'Macau']}),
 ('Q17', 'JP', 'Japan', 'prefecture', 47, ' Prefecture', {}),
 ('Q884', 'KR', 'South Korea', 'province', 17, ' Province', {'city': ['Seoul', 'Busan', 'Incheon', 'Gwangju', 'Daejeon', 'Daegu', 'Ulsan', 'Sejong']}),
 ('Q252', 'ID', 'Indonesia', 'province', 38, '', {}),
 ('Q881', 'VN', 'Vietnam', 'province', 34, '', {'municipality': ['Hanoi', 'Haiphong', 'Huế', 'Da Nang', 'Ho Chi Minh City', 'Cần Thơ']}),
 ('Q664', 'NZ', 'New Zealand', 'region', 16, ' Region| District', {}),
 ('Q155', 'BR', 'Brazil', 'state', 27, '', {'federal district': ['Federal District']}),
 ('Q96', 'MX', 'Mexico', 'state', 32, '', {'capital city': ['Mexico City']}),
 ('Q414', 'AR', 'Argentina', 'province', 24, ' Province', {'capital city': ['Buenos Aires City']}),
 ('Q258', 'ZA', 'South Africa', 'province', 9, '', {}),
 ('Q1033', 'NG', 'Nigeria', 'state', 37, ' State', {'federal territory': ['Federal Capital Territory']}),
 ('Q79', 'EG', 'Egypt', 'governorate', 27, ' Governorate', {}),
 ('Q794', 'IR', 'Iran', 'province', 31, ' Province', {}),
]
ISLES = {'United States Virgin Islands', 'American Samoa', 'Northern Mariana Islands', 'Puerto Rico', 'Guam', 'Ashmore and Cartier Islands', 'Australian Antarctic Territory', 'Cocos (Keeling) Islands', 'Coral Sea Islands', 'Heard Island and McDonald Islands', 'Jervis Bay Territory', 'Christmas Island', 'Norfolk Island', 'plazas de soberanía', 'Sint Eustatius', 'Saba', 'Bonaire', 'Chatham Islands Council',
 'French Polynesia', 'Saint Barthélemy', 'New Caledonia', 'Saint Pierre and Miquelon', 'Saint-Martin', 'Wallis and Futuna', 'French Southern and Antarctic Lands', 'Clipperton Island', 'Lorraine', ''}
# Said otherwise by their people, or in another language
ALSO = {'Baden-Württemberg': 'baden wuerttemberg', 'Bavaria': 'bayern', 'Hesse': 'hessen', 'Lower Saxony': 'niedersachsen', 'North Rhine-Westphalia': 'nordrhein-westfalen|nrw', 'Rhineland-Palatinate': 'rheinland-pfalz', 'Saxony': 'sachsen', 'Saxony-Anhalt': 'sachsen-anhalt', 'Thuringia': 'thüringen', 'Mecklenburg-Vorpommern': 'mecklenburg-western pomerania',
 'Carinthia': 'kärnten', 'Lower Austria': 'niederösterreich', 'Upper Austria': 'oberösterreich', 'Styria': 'steiermark', 'Tyrol': 'tirol', 'Vienna': 'wien', 'Berne': 'bern', 'Grisons': 'graubünden', 'Lucerne': 'luzern', 'Valais': 'wallis', 'Vaud': 'waadt', 'Ticino': 'tessin', 'Zurich': 'zürich',
 'Tuscany': 'toscana', 'Lombardy': 'lombardia', 'Piedmont': 'piemonte', 'Sicily': 'sicilia', 'Sardinia': 'sardegna', 'Apulia': 'puglia', 'Aosta Valley': "valle d'aosta", 'Trentino-South Tyrol': 'trentino-alto adige', 'Brittany': 'bretagne', 'Normandy': 'normandie', 'Occitania': 'occitanie', 'Corsica': 'corse', "Provence-Alpes-Côte d'Azur": 'provence|paca', 'Île-de-France': 'paris region',
 'Andalusia': 'andalucia', 'Catalonia': 'cataluña|catalunya', 'Basque Country': 'euskadi|pais vasco', 'Castile and León': 'castilla y leon', 'Castilla–La Mancha': 'castilla-la mancha|castile-la mancha', 'Aragon': 'aragón', 'Navarre': 'navarra', 'Balearic Islands': 'balearics', 'Valencian Community': 'valencia region', 'Community of Madrid': 'madrid', 'Region of Murcia': 'murcia',
 'North Holland': 'noord-holland', 'South Holland': 'zuid-holland', 'North Brabant': 'noord-brabant|brabant', 'Friesland': 'fryslan', 'Masovian': 'mazowieckie|masovia', 'Lesser Poland': 'malopolskie|malopolska', 'Greater Poland': 'wielkopolskie|wielkopolska', 'Silesian': 'silesia|slaskie', 'Lower Silesian': 'lower silesia|dolnoslaskie', 'Pomeranian': 'pomerania|pomorskie',
 'Quebec': 'québec', 'Newfoundland and Labrador': 'newfoundland', 'British Columbia': 'bc|b.c.', 'Prince Edward Island': 'pei', 'New South Wales': 'nsw', 'Australian Capital Territory': 'act', 'District of Columbia': 'washington dc|washington d.c.|dc', 'Tibet Autonomous Region': 'tibet', 'Inner Mongolia': 'nei mongol', 'Hawaii': "hawai'i", 'Odisha': 'orissa', 'Puducherry': 'pondicherry', 'State of Mexico': 'estado de mexico|edomex', 'KwaZulu-Natal': 'kwazulu natal|kzn', 'Delhi': 'new delhi territory', 'Buenos Aires City': 'ciudad autonoma de buenos aires', 'Huanuco': 'huánuco'}
RENAME = {'Buenos Aires': 'Buenos Aires City', 'Lazio': 'Lazio', 'Mexico': 'State of Mexico', 'Jeju': 'Jeju'}
KM = {'Q712226': 1, 'Q232291': 2.589988110336, 'Q35852': 0.01, 'Q25343': 1e-6}
live = lambda c: [x for x in c if 'P582' not in x.get('q', {}) and x['v'] not in ('somevalue', 'novalue')]
best = lambda c: [x for x in c if x['r'] == 'p'] or c
def counts(o):
    v = {}
    for x in o['c'].get('P1082', []):
        y = x.get('q', {}).get('P585', [None])[0]
        if isinstance(x['v'], dict) and isinstance(y, list): v.setdefault(int(y[0][1:5]), int(float(x['v']['n'])))
    return v
def area(o):
    for x in best(live(o['c'].get('P2046', []))):
        if isinstance(x['v'], dict) and x['v']['u'] in KM: return float(x['v']['n']) * KM[x['v']['u']]
# Not shown, because the figure there is of something else: a town with its surroundings, an area with a claim in Antarctica
NO_PEOPLE, NO_AREA = {'Kuala Lumpur'}, {'Tierra del Fuego'}
own = {l.split()[0]: l.split()[1] for l in open(f'{dl}/regions.ids')}
# ---- the states of the United States, from the Census Bureau
st = {r['NAME']: int(r['POPESTIMATE2025']) for r in csv.DictReader(open(f'{dl}/st.csv')) if r['SUMLEV'] == '040'}
z = zipfile.ZipFile(f'{dl}/gs.zip'); gaz = {}
for l in z.read(z.namelist()[0]).decode('latin1').splitlines()[1:]:
    c = l.split('|'); gaz[c[3]] = (c[0], int(c[4]) / 1e6, int(c[5]) / 1e6)
town = {}
for r in csv.DictReader(open(f'{dl}/sub.csv', encoding='latin1')):
    if r['SUMLEV'] == '162':
        n = re.sub(r'(-Davidson|/Jefferson County)?( metropolitan government| metro government| unified government| consolidated government| city| town| village| borough| municipality| CDP)( \(balance\))?$', '', r['NAME']).replace('Urban ', '')
        town[r['STNAME']] = max(town.get(r['STNAME'], (0, '')), (int(r['POPESTIMATE2025']), n))
# ---- outlines and neighbours
F = [f for f in json.load(open(f'{ne}/ne_50m_admin_1_states_provinces.json', encoding='utf8'))['features'] if f['properties']['iso_a2'] in ('US', 'CA', 'AU', 'BR', 'ZA')]
rings = {}
for f in F:
    g = f['geometry']; ps = g['coordinates'] if g['type'] == 'MultiPolygon' else [g['coordinates']]
    n = f['properties']['name' if f['properties']['iso_a2'] == 'US' else 'name_en'] or f['properties']['name']
    rings[f['properties']['iso_a2'], n] = [[(round(a, 4), round(b, 4)) for a, b in r] for p in ps for r in p[:1]]
def beside(a, b):
    x, y = ({frozenset(e) for r in rings[k] for e in zip(r, r[1:])} for k in (a, b))
    pair = {a[1], b[1]}
    # Only through a lake, and across a river that the outlines draw as water
    return pair not in ({'Michigan', 'Minnesota'}, {'Illinois', 'Michigan'}) and (bool(x & y) or pair in ({'Delaware', 'New Jersey'}, {'District of Columbia', 'Virginia'}, {'District of Columbia', 'Maryland'}))
def thin(ps, tol):
    keep, todo = {0, len(ps) - 1}, [(0, len(ps) - 1)]
    while todo:
        a, b = todo.pop()
        if b - a < 2: continue
        c = math.cos(math.radians(ps[a][1])) or 1e-6; ax, ay, bx, by = ps[a][0] * c, ps[a][1], ps[b][0] * c, ps[b][1]; d, far = -1, 0
        for k in range(a + 1, b):
            x, y = ps[k][0] * c, ps[k][1]; l = (bx - ax) ** 2 + (by - ay) ** 2
            t = 0 if l == 0 else max(0, min(1, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / l)); e = math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay))
            if e > d: d, far = e, k
        if d > tol: keep.add(far); todo += [(a, far), (far, b)]
    return [ps[k] for k in sorted(keep)]
def code(ps):
    s, last = [], (0, 0)
    for p in ps:
        p = (round(p[0] * 100), round(p[1] * 100))
        for a, b in zip(p, last):
            v = (a - b) << 1; v = ~v if a < b else v
            while v >= 32: s.append(chr((32 | v & 31) + 63)); v >>= 5
            s.append(chr(v + 63))
        last = p
    return ''.join(s)
def size(r): return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(r, r[1:]))) / 2
# Names that mean something else when they stand alone: a town, a country, or the same word twice
big = {fold(f['properties']['name']) for f in json.load(open(f'{ne}/ne_10m_populated_places_simple.json', encoding='utf8'))['features'] if f['properties']['pop_max'] > 90000} | {fold(f['properties']['name']) for f in json.load(open(f'{ne}/ne_10m_populated_places_simple.json', encoding='utf8'))['features'] if f['properties']['featurecla'] == 'Admin-0 capital'}
lands = {fold(f['properties'][k]) for f in json.load(open(f'{ne}/ne_50m_admin_0_countries.json', encoding='utf8'))['features'] for k in ('NAME', 'NAME_LONG', 'NAME_EN') if k in f['properties']}
plain = {'washington', 'delta', 'niger', 'plateau', 'rivers', 'north west', 'free state', 'federal district', 'free', 'sucre', 'para', 'acre', 'western', 'central', 'act', 'bc', 'hidalgo', 'colima', 'northern territory region', 'victoria', 'limburg', 'canterbury', 'nelson', 'gold', 'ordu', 'batman', 'van', 'mus', 'capital', 'santa cruz', 'san juan', 'la rioja', 'amazonas', 'cross river', 'niger state', 'alba', 'olt', 'dolj', 'northland', 'wellington', 'west coast', 'southland', 'marlborough', 'highland', 'vienna', 'salzburg', 'north island', 'gifu', 'riau', 'centre', 'ica', 'normandy ', 'jura', 'zug', 'uri', 'kent', 'berne', 'bern', 'zurich', 'lucerne', 'geneva', 'dc', 'washington dc', 'washington d.c.', 'thrace', 'agri', 'tolna', 'vas', 'zala', 'pest', 'hebei ', 'mie', 'nara', 'shiga', 'oita'}
names, figures, shapes, seen, rows = [], [], [], collections.Counter(), []
for q, cc, land, word, count, cut, sorts in C:
    v = []
    for o in all_.values():
        if own[o['q']] != q or o['l'] in ISLES or 'P576' in o['c'] and o['l'] not in ('Gwangju', 'South Jeolla'): continue
        n = o['l']
        for c in filter(None, cut.split('|')): n = n[len(c):] if n.startswith(c) else n[:-len(c)] if n.endswith(c) else n
        if q in ('Q17',): n = n.replace(' Metropolis', '')
        n = RENAME.get(n, n) if q in ('Q414',) and o['q'] == 'Q1486' else n
        v.append((n, o))
    if len(v) != count: print('!!', land, len(v), 'not', count, [n for n, _ in v]); continue
    v.sort(key=lambda x: fold(x[0]))
    years = collections.Counter(y for _, o in v for y in counts(o)); base = max(years, key=lambda y: (years[y] >= 0.8 * count, y if years[y] >= 0.8 * count else years[y])) if years else 0
    names.append(f'={cc}|{land}|{word}')
    for n, o in v:
        seen[fold(n)] += 1
        caps = [label.get(x['v'], '') for x in best(live(o['c'].get('P36', [])))]
        if len(caps) > 1 and n not in ('Canary Islands', 'Jammu and Kashmir'): caps = caps[:1]
        if n in ('Andhra Pradesh',): caps = ['Amaravati']
        p = counts(o); y = base if base in p and cc != 'GB' else max(p, default=0); y = 0 if y and y < base - 12 or n in NO_PEOPLE else y
        people, a = p.get(y, 0), area(o) or 0
        if cc == 'SE' or n in NO_AREA: a = 0
        extra = ['', '', '', '']
        if cc == 'US':
            abbr, landkm, water = gaz[n]; people, y, a = st[n], 2025, landkm + water
            extra = [abbr, min(x['v'][0][1:11] for x in o['c']['P571'] if x['v'][0][1:5] > '1785' and not (n == 'New Mexico' and x['v'][0][1:5] < '1912')) if n != 'District of Columbia' else '', f'{town[n][1]}={town[n][0]}' if n in town else '', f'{landkm:.0f}']
        sort = next((s for s, w in sorts.items() if n in w), '')
        rows.append((cc, n, ALSO.get(n, ''), sort, extra[0], '|'.join(caps), people, y, a, extra))
for s in names:
    pass
text, k = [], 0
index = {(r[0], r[1]): i for i, r in enumerate(rows)}
for s in names:
    text.append(s)
    for r in [r for r in rows if r[0] == s[1:3]]:
        alone = fold(r[1])
        other = alone in big or alone in lands or alone in plain or seen[alone] > 1
        also = [w for w in r[2].split('|') if w]
        text.append(('!' if other else '') + r[1] + (f'~{r[3]}' if r[3] else '') + ''.join('|' + ('!' if fold(w) in big | plain else '') + w for w in also) + (f'|#{r[4]}' if r[4] else ''))
        near = [index[k] for k in rings if k[0] == r[0] and k[1] != r[1] and k in index and (r[0], r[1]) in rings and beside(k, (r[0], r[1]))]
        figures.append('\t'.join([r[5], str(r[6] or ''), str(r[7] or ''), f'{r[8]:.0f}' if r[8] else '', *r[9][1:], ' '.join(map(str, sorted(near)))]))
open(f'{out}/regions.names', 'w', encoding='utf8').write('\n'.join(text) + '\n')
head = '#Wikidata, CC0 1.0; United States: US Census Bureau, Vintage 2025 estimates and 2025 Gazetteer, public domain; borders: Natural Earth, public domain; read 2026-12-25; made by tools/regions.py\n'
open(f'{out}/regions.txt', 'w', encoding='utf8').write(head + '\n'.join(figures) + '\n')
for (cc, n), rs in sorted(rings.items(), key=lambda x: index.get(x[0], 9999)):
    if (cc, n) not in index: print('no region', cc, n); continue
    keep = [r for r in sorted(rs, key=size, reverse=True) if size(r) > 0.05] or rs[:1]
    shapes.append(f'{index[cc, n]}\t' + ' '.join(code(thin(r, 0.04)) for r in keep))
open(f'{out}/shapes.txt', 'w', encoding='utf8').write('#Natural Earth, naturalearthdata.com, 1:50 million; public domain; read 2026-12-25; made by tools/regions.py\n' + '\n'.join(shapes) + '\n')
print(len(rows), 'regions; borders of US states:', sum(len(f.split('\t')[7].split()) for f, r in zip(figures, rows) if r[0] == 'US') // 2, 'without people', [r[1] for r in rows if not r[6]], 'without area', [r[1] for r in rows if not r[8] and r[0] != 'SE'], 'without capital', [r[1] for r in rows if not r[5]])
