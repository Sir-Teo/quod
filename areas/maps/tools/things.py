# Makes src/names.txt and src/things.txt: mountains, rivers, lakes, islands, deserts, oceans and continents.
#   python3 -I things.py <wikidata.jsonl> <folder with the world file and the ocean files of the CIA World Factbook> <folder of Natural Earth geojson> <src>
# Wikidata (CC0 1.0) gives most figures, the Factbook (public domain) others; where they differ by more than 3 %, both are
# kept. Countries and continents come from where a thing lies on the map of Natural Earth (public domain).
import html, json, math, re, sys, unicodedata
from shapely.geometry import Point, shape
from shapely.ops import unary_union
wd, fb, ne, out = sys.argv[1:5]
KIND = {'mountain': 'm', 'river': 'r', 'lake': 'l', 'island': 'i', 'desert': 'd'}
# Islands that are countries or territories as well: their name alone means the country
LAND = 'Greenland|Madagascar|Cuba|Iceland|Ireland|Sri Lanka|Taiwan|Cyprus|Jamaica|Puerto Rico|Trinidad|Malta|Mauritius|Réunion|Guam|Isle of Man|Jersey|Barbados|Curaçao|Aruba|Martinique|Guadeloupe'.split('|')
SHOWN = {'Amazon River': 'Amazon', 'Yellow River': 'Yellow River', 'Red River of the South': 'Red River', 'Pearl River (China)': 'Pearl River', 'Snake River': 'Snake River', 'Orange River': 'Orange River', 'Peace River (Canada)': 'Peace River', 'Kangchenjunga': 'Kanchenjunga', 'Aoraki / Mount Cook': 'Aoraki Mount Cook',
         'Isla Grande de Tierra del Fuego': 'Tierra del Fuego', 'Lake Albert (Africa)': 'Lake Albert', "O'Higgins/San Martín Lake": "Lake O'Higgins", 'Hawaii (island)': 'Hawaii Island', 'Prince of Wales Island (Nunavut)': 'Prince of Wales Island', 'Phuket Island': 'Phuket', 'Bougainville Island': 'Bougainville', 'Madeira Island': 'Madeira', 'São Miguel Island': 'São Miguel',
         'Mount Ossa (Tasmania)': 'Mount Ossa', 'Dom (mountain)': 'Dom', 'Mount Olympus (Washington)': 'Mount Olympus in Washington', 'Mount Baekdu': 'Paektu', 'Jeju Island': 'Jeju', 'Okinawa Island': 'Okinawa', 'Negros Island': 'Negros', 'Gobi Desert': 'Gobi', 'Kalahari Desert': 'Kalahari', "Rub' al Khali": 'Rub al Khali'}
ALSO = {'Mount Everest': 'everest|chomolungma|sagarmatha|qomolangma', 'K2': 'mount godwin austen|chogori', 'Kanchenjunga': 'kangchenjunga', 'Mont Blanc': 'monte bianco|mount blanc', 'Mount Kilimanjaro': 'kilimanjaro|kilimandscharo|uhuru peak', 'Denali': 'mount mckinley|mckinley', 'Aconcagua': 'cerro aconcagua', 'Mount Fuji': 'fuji|fujiyama|fujisan',
        'Mount Vesuvius': 'vesuvius|vesuv', 'Mount Etna': 'etna|aetna', 'Mount Elbrus': 'elbrus', 'Matterhorn': 'monte cervino', 'Snowdon': 'yr wyddfa', 'Krakatoa': 'krakatau', 'Teide': 'pico de teide|mount teide|pico del teide', 'Aoraki Mount Cook': 'aoraki|mount cook|aoraki mount cook', 'Uluru': 'ayers rock', 'Großglockner': 'grossglockner', 'Vinson Massif': 'mount vinson', 'Puncak Jaya': 'carstensz pyramid',
        'Mount Ararat': 'ararat|agri dagi', 'Mount Damavand': 'damavand|demavend', 'Mount Tambora': 'tambora', 'Mount Pinatubo': 'pinatubo', 'Mount St. Helens': 'mount saint helens|st helens', 'Mount Kosciuszko': 'kosciuszko', 'Mount Rainier': 'rainier', 'Popocatépetl': 'popo', 'Mount Kinabalu': 'kinabalu', 'Paektu': 'mount paektu|paektu mountain|baekdu|baekdusan|changbai', 'Mont Ventoux': 'mount ventoux', 'Mount Olympus': 'olympus', 'Toubkal': 'jebel toubkal', 'Triglav': 'mount triglav', 'Moldoveanu Peak': 'moldoveanu', 'Pico de Orizaba': 'citlaltepetl', 'Gerlachovský štít': 'gerlach', 'Sněžka': 'schneekoppe', 'Mount Sinai': 'jebel musa', 'Sugarloaf Mountain': 'sugarloaf|pao de acucar', 'Carrauntoohil': 'carrantuohill',
        'Amazon': 'amazonas|amazonas river', 'Yangtze': 'yangtse|yangzi|chang jiang', 'Yellow River': 'huang he|hwang ho', 'Danube': 'donau', 'Rhine': 'rhein|rhin', 'Yenisey': 'yenisei', 'Dnieper': 'dnepr|dnipro', 'Vistula': 'wisla|weichsel', 'Vltava': 'moldau', 'Elbe': 'labe', 'Oder': 'odra', 'Meuse': 'maas', 'Tagus': 'tajo|tejo', 'Rio Grande': 'rio bravo', 'Irrawaddy': 'ayeyarwady', 'Ganges': 'ganga', 'Douro': 'duero', 'Thames': '', 'Salween': '', 'Tiber': 'tevere', 'Moselle': 'mosel', 'St. Lawrence': 'saint lawrence river',
        'Caspian Sea': 'caspian', 'Lake Malawi': 'lake nyasa', 'Lake Constance': 'bodensee', 'Lake Geneva': 'lac leman|lake leman', 'Issyk-Kul': 'issyk kul|ysyk kol', 'Vänern': 'vanern', 'Vättern': 'vattern', 'Lake Lucerne': 'vierwaldstattersee', 'Sea of Galilee': 'lake tiberias|kinneret|lake kinneret', 'Dead Sea': '', 'Lake Khövsgöl': 'khuvsgul', 'Lake Peipus': 'lake chudskoye', 'Lake Turkana': 'lake rudolf', 'Lake Garda': 'lago di garda|gardasee', 'Lake Como': 'lago di como', 'Lake Maggiore': 'lago maggiore', 'Qinghai Lake': 'koko nor',
        'Tierra del Fuego': '', 'Mallorca': 'majorca', 'Menorca': 'minorca', 'Santorini': 'thera', 'Honshu': '', 'Easter Island': 'rapa nui', 'Rügen': 'rugen', 'Isle of Skye': 'skye', 'Zealand': 'sjaelland', 'Hawaii Island': 'big island|the big island', 'Lewis and Harris': 'isle of lewis', 'Corsica': 'corse', 'Crete': 'kreta', 'Great Britain': '', 'New Guinea': '', 'Borneo': 'kalimantan',
        'Sahara': 'sahara desert', 'Gobi': '', 'Kalahari': '', 'Namib': 'namib desert', 'Rub al Khali': 'empty quarter', 'Taklamakan Desert': 'taklamakan|taklimakan', 'Atacama Desert': 'atacama', 'Negev': 'negev desert', 'Mojave Desert': 'mojave', 'Thar Desert': 'thar|great indian desert', 'Patagonian Desert': '', 'Karakum Desert': 'karakum', 'Kyzylkum Desert': 'kyzylkum', 'Sonoran Desert': 'sonora desert'}
PART = {'Mount Elbrus': 'Europe', 'Mauna Loa': 'Oceania', 'Mauna Kea': 'Oceania', 'Hawaii Island': 'Oceania', 'Maui': 'Oceania', 'Oahu': 'Oceania', 'New Guinea': 'Oceania', 'Puncak Jaya': 'Oceania', 'Mount Vesuvius': 'Europe', 'Caspian Sea': 'Europe,Asia', 'Ural': 'Europe,Asia', 'Teide': 'Africa', 'Tenerife': 'Africa', 'Gran Canaria': 'Africa', 'Lanzarote': 'Africa', 'Fuerteventura': 'Africa', 'La Palma': 'Africa', 'Madeira': 'Africa', 'Socotra': 'Asia',
        'Dykh-Tau': 'Europe', 'Shkhara': 'Europe,Asia', 'Kazbek': 'Europe,Asia', 'Mount Sinai': 'Asia', 'Negev': 'Asia', 'Piton de la Fournaise': 'Africa', 'Piton des Neiges': 'Africa', 'Réunion': 'Africa', 'Martinique': 'North America', 'Guadeloupe': 'North America', 'Easter Island': 'Oceania', 'Cyprus': 'Asia,Europe', 'Trinidad': 'North America', 'Aruba': 'North America', 'Curaçao': 'North America', 'Timor': 'Asia', 'Dead Sea': 'Asia', 'Sakhalin': 'Asia', 'Wrangel Island': 'Asia', 'Vinson Massif': 'Antarctica', 'Mount Erebus': 'Antarctica', 'Lake Vostok': 'Antarctica', 'Spitsbergen': 'Europe', 'Bioko': 'Africa', 'Severny Island': 'Europe', 'Mount Cameroon': 'Africa', 'Great Britain': 'Europe', 'Mount Ararat': 'Asia', 'Phuket': 'Asia', 'Mount Pico': 'Europe', 'São Miguel': 'Europe',
        'Danube': 'Europe', 'Euphrates': 'Asia', 'Tigris': 'Asia', 'Don': 'Europe', 'Volga': 'Europe', 'Dnieper': 'Europe', 'Neva': 'Europe', 'Pechora': 'Europe', 'Kama': 'Europe', 'Daugava': 'Europe', 'Dniester': 'Europe', 'Lake Ladoga': 'Europe', 'Lake Onega': 'Europe', 'Lake Peipus': 'Europe'}
load = lambda n: json.load(open(f'{ne}/{n}.json', encoding='utf8'))['features']
low = lambda p: {k.lower(): v for k, v in p.items()}
lands = [(low(f['properties']), shape(f['geometry']).buffer(0)) for f in load('ne_50m_admin_0_countries')]
code = lambda p: {'France': 'FR', 'Norway': 'NO', 'Kosovo': 'XK', 'N. Cyprus': 'CY', 'Somaliland': 'SO'}.get(p['name'], p['iso_a2_eh'] if len(p['iso_a2_eh']) == 2 else p['iso_a2'])
def near(at, reach):
    """Countries within so many kilometres, the nearest first."""
    q = Point(at[1], at[0]); v = []
    for p, g in lands:
        if g.distance(q) < 5: v.append((g.distance(q) * 111.2 * (math.cos(math.radians(at[0])) if g.distance(q) else 0) , p))
    v.sort(key=lambda x: x[0]); return [(d, p) for d, p in v if d <= max(reach, v[0][0] + 0.001)] if v else []
def degrees(t):
    m = re.findall(r'(\d+)°(?:(\d+)\')?(?:([\d.]+)")?([NSEW])', t)
    if len(m) != 2: return None
    v = [(float(a) + float(b or 0) / 60 + float(c or 0) / 3600) * (-1 if s in 'SW' else 1) for a, b, c, s in m]
    return v
UNIT = {'length': [('kilometre', 1), ('mile', 1.609344)], 'area': [('square kilometre', 1), ('square mile', 2.589988)], 'elevation': [('metre', 1), ('foot', 0.3048), ('kilometre', 1000)], 'depth': [('metre', 1), ('foot', 0.3048)]}
# A page lists the pictures and books behind the figures of a statement in the same way: the first foreign line ends it
def figure(o, f):
    v = []
    for rank, t in o.get(f, []):
        m = re.fullmatch(r'(-?[\d,.]+)(?:±[\d.,]+)? (.*)', t)
        if m is None:
            if degrees(t): continue
            break
        k = dict(UNIT[f]).get(m[2])
        if k is None: break
        if rank != 'deprecated': v.append((rank != 'preferred', float(m[1].replace(',', '')) * k))
    return min(v, key=lambda x: x[0])[1] if v else None
plain = lambda t: re.sub(r'\s+', ' ', html.unescape(re.sub(r'<[^>]+>', ' ', t)))
W = json.load(open(fb + '/world.json', encoding='utf8'))['Geography']
book = {}
def told(kind, t, f, unit):
    for m in re.finditer(r'([^;:<>()]+?)\s*(?:\([^)]*\))?\s*([\d,.]+) (?:' + unit + r')\b', plain(t)):
        book[kind, f, m[1].strip().lower()] = float(m[2].replace(',', ''))
told('mountain', W['Elevation']['note'], 'elevation', 'm')
told('lake', W['Major lakes (area sq km)']['text'], 'area', 'sq km')
told('river', W['Major rivers (by length in km)']['text'], 'length', 'km')
book = {k: v for k, v in book.items() if ' - ' not in k[2]}
def show(x): return f'{x:.0f}' if abs(x) >= 100 else f'{x:.1f}'.rstrip('0').rstrip('.')
names, rows, odd = [], [], []
def add(kind, name, also, part, land, at, **f):
    names.append(kind + name + ('|' + also if also else ''))
    cell = lambda k: '' if f.get(k) is None else f[k] if isinstance(f[k], str) else show(f[k]) + 'w'
    rows.append('\t'.join([part, land, f'{at[0]:.2f} {at[1]:.2f}' if at else ''] + [cell(k) for k in ('elevation', 'length', 'area', 'depth')]))
# Figures of Wikidata that contradict every other source are left out, and those of the parts of the Sahara
WRONG = {('Gobi', 'area'), ('Palawan', 'area'), ('Lake Titicaca', 'depth'), ('Lake Athabasca', 'depth'), ('Tonlé Sap', 'depth'), ('Dead Sea', 'depth'), ('Lake Kariba', 'depth'), ('Mount Pico', 'area'), ('Stromboli', 'area'), ('Atacama Desert', 'area'), ('Libyan Desert', 'area'), ('Nubian Desert', 'area'), ('Manhattan', 'area'), ('Staten Island', 'area'), ('Sylt', 'area'), ('Zanzibar', 'area'), ('Corfu', 'area'), ('Fraser', 'length')}
# The other figure of the source, where its first one is that of the province or of all islands together, by the outline of Natural Earth
ALONE = {'Great Britain': 209331, 'Lombok': 4514}
# Islands that several countries share
SHARED = {'New Guinea': 'ID PG', 'Borneo': 'ID MY BN', 'Hispaniola': 'DO HT', 'Timor': 'ID TL', 'Tierra del Fuego': 'AR CL', 'Ireland': 'IE GB', 'Cyprus': 'CY', 'Usedom': 'DE PL', 'Saint Martin': 'FR NL'}
# Its middle and its countries by the outline of a lake, because many positions there are rounded to ten degrees
flat = lambda t: re.sub('[^a-z]', '', unicodedata.normalize('NFD', t.lower())).replace('lake', '')
LAKES = {}
for g in load('ne_10m_lakes'):
    p = low(g['properties'])
    if p.get('name'): LAKES.setdefault(flat(p['name']), []).append(shape(g['geometry']).buffer(0))
LAKES = {k: max(v, key=lambda g: g.area) for k, v in LAKES.items()}
seen = set()
for l in open(wd, encoding='utf8'):
    o = json.loads(l); kind, title = o['key'].split(':', 1)
    if kind not in KIND or 'q' not in o or o['key'] in seen: continue
    seen.add(o['key'])
    name = SHOWN.get(title) or re.sub(r' \(.*\)$', '', title)
    if kind == 'river' and title not in SHOWN: name = re.sub('^River | River$', '', name)
    at = next((d for r, t in o.get('at', []) for d in [degrees(t)] if d and r != 'deprecated'), None)
    f = {k: figure(o, k) if (name, k) not in WRONG else None for k in UNIT}
    if name in ALONE: f['area'] = ALONE[name]
    for k in ('elevation', 'length', 'area'):
        b = book.get((kind, k, name.lower())) or book.get((kind, k, name.lower().replace('mount ', '')))
        if b is None: continue
        if f[k] is None or abs(b / f[k] - 1) < 0.03 and kind == 'mountain': f[k] = show(b) + 'f'
        elif abs(b / f[k] - 1) > 0.03: f[k] = ' '.join([show(f[k]) + 'w', show(b) + 'f'][::-1 if name == 'Amur' else 1])
    want = {'mountain': 'elevation', 'river': 'length', 'lake': 'area', 'island': 'area', 'desert': 'area'}[kind]
    if f[want] is None: odd.append(('no', want, name)); 
    if all(f[k] is None for k in ('elevation', 'length', 'area', 'depth')) and not at: continue
    if kind in ('river', 'desert', 'island'): f['elevation'] = f['depth'] = None
    if kind != 'river': f['length'] = None
    n = near(at, {'mountain': 4, 'lake': 12, 'island': 5, 'desert': 0, 'river': 0}[kind]) if at else []
    # A great lake reaches farther than its middle
    if kind == 'lake' and f['area']:
        r = math.sqrt(float(str(f['area']).split('w')[0].rstrip('f')) / math.pi); n = near(at, 0) and [x for x in near(at, r * 1.1)]
    codes = [code(p) for d, p in n]
    g = LAKES.get(flat({'Lake Constance': 'Bodensee', 'Lake Khövsgöl': 'Hovsgol Nuur', 'Lake Nicaragua': 'Lago de Nicaragua'}.get(name, name))) if kind == 'lake' else None
    if g is not None and (at is None or g.distance(Point(at[1], at[0])) < 8):
        q = g.representative_point(); at = [q.y, q.x]
        n = sorted(((-l.intersection(g.buffer(0.1)).area, p) for p, l in lands if l.distance(g) < 0.1), key=lambda x: x[0]); codes = [code(p) for d, p in n]
    elif name == 'Caspian Sea': codes = ['KZ', 'TM', 'IR', 'AZ', 'RU']
    elif kind == 'lake': print('no outline', name, at, codes)
    part = 'South America' if (kind, name) == ('river', 'Madeira') else PART.get(name) or ','.join(dict.fromkeys({'Seven seas (open ocean)': '', 'North America': 'North America'}.get(p['continent'], p['continent']) for d, p in n[:1]))
    if name not in PART and part == 'Europe' and codes[:1] == ['RU'] and at and at[1] > 60: part = 'Asia'
    if kind in ('river', 'desert'): codes = []
    if name in SHARED: codes = SHARED[name].split()
    add(KIND[kind].upper() if name in LAND else KIND[kind], name, ALSO.get(name, ''), part, ' '.join(dict.fromkeys(codes)), None if kind == 'river' else at, **f)
# Rivers that are usually counted as one, by the length of the Factbook
for name, part in (('Mississippi-Missouri', 'North America'), ('Yenisey-Angara', 'Asia'), ('Ob-Irtysh', 'Asia')):
    add('r', name, '', part, '', None, length=show(book['river', 'length', name.lower()]) + 'f')
# ---------- oceans and continents ----------
for x, name, also in (('zn', 'Pacific Ocean', 'pacific'), ('zh', 'Atlantic Ocean', 'atlantic'), ('xo', 'Indian Ocean', ''), ('oo', 'Southern Ocean', 'antarctic ocean'), ('xq', 'Arctic Ocean', '')):
    g = json.load(open(f'{fb}/{x}.json', encoding='utf8'))['Geography']; e = g['Elevation']
    area = float(re.match(r'([\d.]+) million', plain(g['Area']['total ']['text']))[1]) * 1e6
    m = re.search(r'(.*?) -([\d,]+) m', plain(e['lowest point']['text']))
    a = {'zn': (0, -160), 'zh': (0, -25), 'xo': (-20, 80), 'oo': (-65, 90), 'xq': (90, 0)}[x]
    add('o', name, also, '', '', a, area=show(area) + 'f', depth=m[2].replace(',', '') + 'f')
    names[-1] += '#' + m[1].replace(' unnamed deep', '').replace('southern end of', 'the southern end of') + '#' + re.search(r'-([\d,]+) m', e['mean depth']['text'])[1].replace(',', '')
open(out + '/names.txt', 'w', encoding='utf8').write('\n'.join(names) + '\n')
open(out + '/things.txt', 'w', encoding='utf8').write('#Wikidata, CC0 1.0, and CIA World Factbook, last edition, February 2026, public domain; read 2026-12-25; made by tools/things.py\n' + '\n'.join(rows) + '\n')
print(len(names), 'things')
print(*odd, sep='\n')
