# Makes src/shapes.txt: countries, disputed areas, lakes and rivers of Natural Earth, simplified, each border stored once.
#   python3 -I shapes.py <folder with the geojson files of github.com/nvkelso/natural-earth-vector> <countries.tsv> <shapes.txt>
# A line of the file is a kind, fields with tabs between them, and paths. A path is what Google calls an encoded polyline, in
# hundredths of a degree, longitude first. Rings of countries are numbers of arcs, -1 for the first one walked backwards.
import json, math, os, re, sys
from collections import defaultdict
src, table, out = sys.argv[1:4]
def load(n):
    return json.load(open(os.path.join(src, n + '.json'), encoding='utf8'))['features']
def low(p):
    return {k.lower(): v for k, v in p.items()}
def q(p):
    return (round(p[0] * 100), round(p[1] * 100))
def code(ps):
    s, last = [], (0, 0)
    for p in ps:
        for a, b in zip(p, last):
            v = (a - b) << 1
            v = ~v if a < b else v
            while v >= 32:
                s.append(chr((32 | v & 31) + 63)); v >>= 5
            s.append(chr(v + 63))
        last = p
    return ''.join(s)
def thin(ps, tol):
    """Douglas and Peucker, with longitudes as long as they are on the ground."""
    keep, todo = {0, len(ps) - 1}, [(0, len(ps) - 1)]
    while todo:
        a, b = todo.pop()
        if b - a < 2: continue
        c = math.cos(math.radians(ps[a][1] / 100)) or 1e-6
        ax, ay, bx, by = ps[a][0] * c, ps[a][1], ps[b][0] * c, ps[b][1]
        d, far = -1, 0
        for k in range(a + 1, b):
            x, y = ps[k][0] * c, ps[k][1]
            l = (bx - ax) ** 2 + (by - ay) ** 2
            t = 0 if l == 0 else max(0, min(1, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / l))
            e = math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay))
            if e > d: d, far = e, k
        if d > tol: keep.add(far); todo += [(a, far), (far, b)]
    return [ps[k] for k in sorted(keep)]
def clean(ring):
    r = []
    for p in map(q, ring):
        if not r or r[-1] != p: r.append(p)
    return r
def polys(g):
    return g['coordinates'] if g['type'] == 'MultiPolygon' else [g['coordinates']]
def area(r):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(r, r[1:] + r[:1]))) / 2e4 * math.cos(math.radians(sum(p[1] for p in r) / len(r) / 100))

names = {}
for l in open(table, encoding='utf8'):
    if l[0] != '#':
        f = l.rstrip('\n').split('\t'); names[f[0]] = (f[2], f[3].replace('|', ','), f[4])
# Areas that Natural Earth has as countries of their own, though hardly anybody recognises them as such, or a claim is open:
# they are drawn with the country that most others see them in, and hatched
WITHIN = {'Somaliland': 'SO', 'Northern Cyprus': 'CY', 'Siachen Glacier': 'IN'}
ABOUT = {'Arunachal Pradesh': 'IN CN', 'Jammu and Kashmir': 'IN PK', 'Shaksam Valley': 'CN IN', 'Aksai Chin': 'CN IN', 'Gilgit-Baltistan': 'PK IN', 'Abyei': 'SD SS', 'Golan Heights': 'IL SY', 'Ilemi Triangle': 'KE SS',
         'W. Sahara': 'EH MA', 'Kuril Is.': 'RU JP', 'Abkhazia': 'GE', 'Transnistria': 'MD', 'South Ossetia': 'GE', 'Crimea': 'UA RU', "Donetsk People's Republic": 'UA', "Luhansk People's Republic": 'UA', 'Courantyne Headwaters': 'GY SR', 'Lawa Headwaters': 'GF SR', 'Demchok': 'IN CN'}
countries, rings = [], []
for f in load('ne_50m_admin_0_countries'):
    p = f['properties']; iso = p['ISO_A2_EH']; iso = WITHIN.get(p['ADMIN'], iso)
    if iso == '-99': raise SystemExit('no code for ' + p['ADMIN'])
    if p['ADMIN'] == 'Ashmore and Cartier Islands' or iso not in names: iso = {'Ashmore and Cartier Islands': 'AU', 'Indian Ocean Territories': 'AU'}.get(p['ADMIN'], iso)
    c = next((c for c in countries if c['iso'] == iso), None)
    if not c: c = {'iso': iso, 'rings': [], 'at': (p['LABEL_X'], p['LABEL_Y'])}; countries.append(c)
    for poly in polys(f['geometry']):
        for k, r in enumerate(poly):
            r = clean(r)
            if r[0] == r[-1]: r.pop()
            if len(r) > 2: c['rings'].append(len(rings)); rings.append((r, k > 0))
# Where three meet, or where the neighbours of a point are not the same in two rings, an arc begins
beside = defaultdict(set); used = defaultdict(int)
for r, _ in rings:
    for i, p in enumerate(r):
        beside[p].add(frozenset((r[i - 1], r[(i + 1) % len(r)]))); used[p] += 1
joint = {p for p, s in beside.items() if len(s) > 1}
arcs, number, tolerance = [], {}, {}
def arc(ps, tol):
    key = tuple(ps); back = key[::-1]
    if key in number: k = number[key]; tolerance[k] = min(tolerance[k], tol); return k + 1
    if back in number: k = number[back]; tolerance[k] = min(tolerance[k], tol); return -(k + 1)
    number[key] = len(arcs); tolerance[len(arcs)] = tol; arcs.append(ps); return len(arcs)
for c in countries:
    pts = [p for i in c['rings'] for p in rings[i][0]]
    size = min(max(p[0] for p in pts) - min(p[0] for p in pts), max(p[1] for p in pts) - min(p[1] for p in pts))
    tol = min(2.0, max(0.3, size / 400)); c['walk'] = []
    for i in c['rings']:
        r, hole = rings[i]
        ends = [k for k, p in enumerate(r) if p in joint]
        if ends: r = r[ends[0]:] + r[:ends[0]]
        elif (m := r.index(min(r))): r = r[m:] + r[:m]   # so that a hole and the island in it begin alike
        ends = [k for k, p in enumerate(r) if p in joint] or [0]
        if not hole and len(c['rings']) > 1 and area(r) < 0.00005 * sum(area(rings[j][0]) for j in c['rings']) and area(r) < 0.02: continue
        c['walk'].append(('h' if hole else '') + ' '.join(str(arc(r[a:b + 1] if b < len(r) else r[a:] + r[:1], tol)) for a, b in zip(ends, ends[1:] + [len(r)])))
o = ['#Natural Earth 5.2.0-pre, naturalearthdata.com, 1:50 million, rivers and towns 1:10 million; public domain; read 2026-12-25; made by tools/shapes.py']
kept = [thin(a, tolerance[k]) for k, a in enumerate(arcs)]
o += ['A\t' + code(a) for a in kept]
for c in sorted(countries, key=lambda c: c['iso']):
    n, also, part = names[c['iso']]
    o.append('\t'.join(['C', c['iso'], n, also, part, code([q(c['at'])]), ';'.join(c['walk'])]))
# ---------- what is disputed ----------
note = lambda t: t.replace('Admin. By', 'administered by').replace('Admin. by', 'administered by').replace('Self admin.', 'administers itself').replace('Azer.', 'Azerbaijan').replace('Claimed', 'claimed').replace('Ceded', 'ceded').replace(';', ',')
FULL = {'W. Sahara': 'Western Sahara, the part west of the wall', 'N. Cyprus': 'Northern Cyprus', 'Kuril Is.': 'the southern Kuril Islands', "Donetsk People's Republic": 'a part of the Donetsk region', "Luhansk People's Republic": 'a part of the Luhansk region', 'Lawa Headwaters': 'the land at the Lawa', 'Courantyne Headwaters': 'the land at the Courantyne'}
ABOUT.update({'Somaliland': 'SO', 'N. Cyprus': 'CY', 'Siachen Glacier': 'IN PK'})
seen = set()
for f in load('ne_50m_admin_0_breakaway_disputed_areas'):
    p = f['properties']; n = p['BRK_NAME']
    if n not in ABOUT: print('left out', n); continue
    r = [thin(clean(x[0]), 1.0) for x in polys(f['geometry'])]
    o.append('\t'.join(['D', FULL.get(n, n), ABOUT[n], note(p['NOTE_BRK'])] + [code(x) for x in r if len(x) > 3]))
# ---------- water ----------
wide = lambda r: max(max(p[k] for p in r) - min(p[k] for p in r) for k in (0, 1))
for f in load('ne_50m_lakes'):
    p = low(f['properties']); r = [thin(clean(x[0]), 1.0) for x in polys(f['geometry'])]
    r = [x for x in r if len(x) > 3]
    # A pond is not seen on any map here, and the Kakhovka reservoir has been empty since its dam broke in 2023
    if r and p['scalerank'] <= 6 and p['name'] != 'Kakhovka Reservoir' and max(map(wide, r)) > 25: o.append('\t'.join(['L', p['name'] or '', str(int(p['scalerank']))] + [code(x) for x in r]))
flow = defaultdict(lambda: [99, []])
for f in load('ne_10m_rivers_lake_centerlines'):
    p = low(f['properties']); n = p.get('name_en') or p['name'] or ''
    if p['scalerank'] > 6 or not f['geometry']: continue
    # The source calls the Snake River, its number 103, by the name of the Columbia, into which it flows
    if p['rivernum'] == 103: n = 'Snake'
    g = f['geometry']; g = g['coordinates'] if g['type'] == 'MultiLineString' else [g['coordinates']]
    w = flow[n or 'x%d' % id(f)]; w[0] = min(w[0], int(p['scalerank'])); w[1] += [thin(clean(x), 2.5) for x in g if len(clean(x)) > 1]
for n, (rank, ls) in sorted(flow.items()):
    o.append('\t'.join(['R', '' if re.fullmatch(r'x\d+', n) else n, str(rank)] + [code(x) for x in ls]))
# ---------- towns ----------
per = defaultdict(int); towns = []
P = sorted((low(f['properties']) for f in load('ne_10m_populated_places_simple')), key=lambda p: (p['adm0cap'] != 1, p['scalerank'], -(p['pop_max'] or 0)))
for p in P:
    iso = p['iso_a2']; iso = 'XK' if p['adm0name'] == 'Kosovo' else iso
    if p['scalerank'] <= 3 or per[iso] < 9: per[iso] += 1; towns.append((p['scalerank'], p['name'], iso, p['adm0cap'], p['longitude'], p['latitude']))
o += ['\t'.join(['T', n, iso, str(int(s)) + ('c' if c == 1 else ''), code([q((x, y))])]) for s, n, iso, c, x, y in sorted(towns, key=lambda t: (t[3] != 1, t[0], t[1]))]
open(out, 'w', encoding='utf8').write('\n'.join(o) + '\n')
print(len(arcs), 'arcs', sum(map(len, arcs)), 'points, kept', sum(map(len, kept)), len(countries), 'countries', len(towns), 'towns')
