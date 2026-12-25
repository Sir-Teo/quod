"""Makes the tables of areas/earth/src from files that were fetched once; needs shapely.

ground.py <folder with the files> <Natural Earth ne_50m_admin_0_countries.json> <crates/quod-facts/data/countries.tsv> <out folder>

quakes.csv     USGS ANSS Comprehensive Catalog, earthquake.usgs.gov/fdsnws/event/1/query?format=csv&minmagnitude=7&starttime=1900-01-01
quakesdead.json, quakesbig.json, erup.json, erupdead.json, volc*.json   NOAA NCEI Global Significant Earthquake and Volcano databases
ics.ttl        International Chronostratigraphic Chart 2026-06, CC BY 4.0
co2ann.csv co2gl.csv   NOAA GML, Mauna Loa and global means
temp.csv       GISTEMP, as github.com/datasets/global-temp passes it on
"""
import csv, json, re, sys
from shapely.geometry import shape, Point

src, ne, countries, out = sys.argv[1:]
TAKEN = 'taken 2026-12-25'
read = lambda n: open(f'{src}/{n}', encoding='utf-8')
num = lambda x: f'{float(x):.10g}'


def write(name, head, rows):
    rows = ['\t'.join(str(c).replace('\t', ' ').strip() for c in r).rstrip('\t') for r in rows]
    open(f'{out}/{name}', 'w', encoding='utf-8').write(''.join(f'#{h}\n' for h in head) + '\n'.join(rows) + '\n')
    print(name, len(rows))


names = {}
for l in open(countries, encoding='utf-8'):
    c = l.rstrip('\n').split('\t')
    if not l.startswith('#') and len(c) > 3:
        names[c[0]] = c
NAMED = {n.lower(): k for k, c in names.items() for n in [c[2], *c[3].split('|')] if n}
LAND = [(f['properties'], shape(f['geometry'])) for f in json.load(open(ne))['features']]


def near(lat, lon, place=''):
    """The country that the name of the place ends with, or else the one whose land is nearest, within 3 degrees."""
    words = re.sub(r'( region| Earthquake)$', '', place).split(', ')[-1].lower()
    if words in NAMED:
        return NAMED[words]
    p = Point(lon, lat)
    d, c = min((g.distance(p), k['ISO_A2_EH']) for k, g in LAND)
    return c if d < 3 and len(c) == 2 else ''


# Strong earthquakes
rows = []
for r in csv.DictReader(read('quakes.csv')):
    place = re.sub(r'^(The )?\d{4} ', '', r['place']).replace('?iso', 'Oiso')
    rows.append((r['time'][:10], num(r['mag']), f"{float(r['latitude']):.1f} {float(r['longitude']):.1f}", num(round(float(r['depth']))) if r['depth'] else '', near(float(r['latitude']), float(r['longitude']), place), place))
rows.sort()
write('quakes.txt', ['USGS, ANSS Comprehensive Earthquake Catalog, magnitude 7 and more since 1900, public domain, ' + TAKEN, 'date, magnitude, position, depth in km, nearest country, place'], rows)

title = lambda t: re.sub(r"[A-Za-zÀ-ÿ']+", lambda m: m[0].capitalize() if m[0].lower() not in ('of', 'and', 'the', 'near') else m[0].lower(), t)
rows = {}
# The first file has those with 10,000 deaths without counting the tsunami, the second adds the very strong ones
for r in [r for f in ('quakesdead.json', 'quakesbig.json') for r in json.load(read(f))['items']]:
    n = r.get('deathsTotal') or r.get('deaths') or 0
    if n < 10000:
        continue
    date = str(r['year']) + ''.join(f'-{r[k]:02d}' for k in ('month', 'day') if r.get(k))
    place = title(r['locationName'].split(';')[0].replace(':  ', ': ').strip())
    key = (r['year'], round(r.get('latitude') or 0), round(r.get('longitude') or 0))
    if key not in rows or n > rows[key][2]:
        rows[key] = (date, num(r['eqMagnitude']) if r.get('eqMagnitude') else '', n, near(r['latitude'], r['longitude']) if r.get('latitude') else '', place, f"{r['latitude']:g} {r['longitude']:g}" if r.get('latitude') else '')
write('deadly.txt', ['NOAA NCEI/WDS Global Significant Earthquake Database, 10,000 deaths and more, doi 10.7289/V5TD9V7K, public domain, ' + TAKEN, 'date, magnitude if known, deaths with those of the tsunami and fires, nearest country, place, position'], sorted(rows.values(), key=lambda r: -r[2]))

# Volcanoes and great eruptions
V = {}
for k in ('', *map(str, range(2, 10))):
    for r in json.load(read(f'volc{k}.json'))['items']:
        V[r['id']] = r
rows = []
for r in V.values():
    if r.get('elevation') is None or r['name'].startswith('Unnamed'):
        continue
    rows.append((r['name'], near(r['latitude'], r['longitude']), f"{r['latitude']:g} {r['longitude']:g}", r['elevation'], r.get('morphology', ''), {'D1': '1964', 'D2': '1900', 'D3': '1800', 'D4': '1700', 'D5': '1500', 'D6': '1', 'D7': 'BC'}.get(r.get('timeErupt'), '')))
write('volcanoes.txt', ['NOAA NCEI/WDS Global Volcano Locations Database, public domain, ' + TAKEN, 'name, nearest country, position, height in m, form, last eruption in or after'], sorted(rows, key=lambda r: r[0]))
rows = {}
for f in ('erup.json', 'erupdead.json'):
    for r in json.load(read(f))['items']:
        rows[r['id']] = (str(r['year']) + ''.join(f'-{r[k]:02d}' for k in ('month', 'day') if r.get(k)), r['name'], near(r['latitude'], r['longitude']), r.get('vei', ''), r.get('deathsTotal') or r.get('deaths') or '', f"{r['latitude']:g} {r['longitude']:g}")
write('eruptions.txt', ['NOAA NCEI/WDS Global Significant Volcanic Eruptions Database, explosivity 6 and more or 1000 deaths and more, doi 10.7289/V5JW8BSH, public domain, ' + TAKEN, 'year, volcano, nearest country, explosivity, deaths, position'], sorted(rows.values(), key=lambda r: int(re.match(r'-?\d+', r[0])[0])))

# Ages of the Earth
rows = []
for b in re.split(r'\n(?=gtsd:\w+\n)', read('ics.ttl').read()):
    m = re.match(r'gtsd:(\w+)\n', b)
    rank = re.search(r'gts:rank rank:([\w-]+)', b)
    if not m or not rank:
        continue
    edge = lambda k: re.search(rf'time:{k}\s*\[(.*?)\]', b, re.S)
    v = []
    for k in ('hasBeginning', 'hasEnd'):
        e = edge(k)[1]
        n = re.search(r'inMYA\s+"?([\d.]+)', e)
        d = re.search(r'marginOfError\s+"?([\d.]+)', e)
        v.append((n[1] if n else '?', d[1] if d else ''))
    up = re.search(r'skos:broader gtsd:(\w+)', b)
    label = re.search(r'"([^"]+)"@en\b', b[b.find('skos:prefLabel'):]) if 'skos:prefLabel' in b else None
    # Some have their name only in the address: LowerCretaceous
    rows.append((rank[1], label[1] if label and not label[1].startswith(('International', 'A time')) else re.sub(r'(?<=[a-z])(?=[A-Z0-9])', ' ', m[1]), *v[0], *v[1], up[1] if up else ''))
    if '?' in (v[0][0], v[1][0]):
        print('no figure', rows[-1])
order = ['Super-Eon', 'Eon', 'Era', 'Period', 'Sub-Period', 'Epoch', 'Age']
rows.sort(key=lambda r: (order.index(r[0]) if r[0] in order else 9, float(r[2]) if r[2] != '?' else 0))
print(sorted({r[0] for r in rows}))
write('ages.txt', ['International Commission on Stratigraphy, International Chronostratigraphic Chart 2026-06 (Cohen et al. 2013, updated), CC BY 4.0, ' + TAKEN, 'rank, name, begin in million years ago, its margin, end, its margin, part of'], rows)

# Carbon dioxide
row = lambda n: {r[0]: (r[1], r[2]) for r in csv.reader(l for l in read(n) if l[0].isdigit())}
a, g = row('co2ann.csv'), row('co2gl.csv')
write('co2.txt', ['NOAA Global Monitoring Laboratory, Trends in CO2, annual means (Lan, Tans, Thoning), doi 10.15138/9N0H-ZH07, CC0 1.0, ' + TAKEN, 'year, Mauna Loa in ppm, margin, mean of the world in ppm, margin'], [(y, *a[y], *g.get(y, ('', ''))) for y in sorted(a)])
warm = {r['Year']: num(round(float(r['Mean']), 2)) for r in csv.DictReader(read('temp.csv')) if r['Source'] == 'GISTEMP'}
write('warming.txt', ['NASA GISS Surface Temperature Analysis (GISTEMP v4), means of land and sea, public domain, ' + TAKEN, 'year, degrees above the mean of 1951-1980'], [(y, warm[y]) for y in sorted(warm) if y <= '2025'])
