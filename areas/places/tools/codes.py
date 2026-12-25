# Makes the packs with American towns, counties, ZIP codes and area codes, and with airports; and src/codes.names, the airport
# codes that are read when they stand alone.
#   python3 -I codes.py <folder with the downloads> <src>
# sub.csv, co.csv, gc.zip, zp.txt, zc.txt: US Census Bureau (public domain). airports.csv, countries.csv: OurAirports (public
# domain). p1.txt: libphonenumber (Apache License 2.0).
import collections, csv, re, sys, zipfile
dl, out = sys.argv[1:3]
rd = lambda n, e='utf8': list(csv.DictReader(open(f'{dl}/{n}', encoding=e)))
def put(n, head, v): open(f'{out}/{n}', 'w', encoding='utf8').write(f'#{head}; read 2026-12-25; made by tools/codes.py\n' + '\n'.join(v) + '\n'); print(n, len(v))
states = [l.rstrip('\n').split('#')[-1] for l in open(f'{out}/regions.names', encoding='utf8')][1:52]
full = [re.split(r'[|~]', l.lstrip('!'))[0].strip() for l in open(f'{out}/regions.names', encoding='utf8')][1:52]
abbr = dict(zip(full, states))
def bare(n):
    n = n.replace('Nashville-Davidson', 'Nashville').replace('Louisville/Jefferson County', 'Louisville').replace('Urban Honolulu', 'Honolulu').replace('Lynchburg, Moore County', 'Lynchburg').replace('Hartsville/Trousdale County', 'Hartsville')
    n = re.sub(r'^(Athens|Augusta|Cusseta|Georgetown)-.*', r'\1', n)
    return re.sub(r'( metropolitan government| metro government| unified government| consolidated government| city| town| village| borough| municipality| CDP| corporation)?( \(balance\))?$', '', n)
# ---- counties
z = zipfile.ZipFile(f'{dl}/gc.zip'); gaz = {}
for l in z.read(z.namelist()[0]).decode('latin1').splitlines()[1:]:
    c = l.split('|'); gaz[c[1]] = (int(c[5]) + int(c[6])) / 1e6
county, C = {}, []
for r in rd('co.csv', 'latin1'):
    if r['SUMLEV'] != '050': continue
    f = r['STATE'] + r['COUNTY']; county[f] = len(C)
    C.append(f"{r['CTYNAME']}\t{abbr[r['STNAME']]}\t{r['POPESTIMATE2025']}\t{gaz[f]:.0f}")
put('counties.txt', 'US Census Bureau, Vintage 2025 estimates and 2025 Gazetteer, public domain', C)
# ---- towns, with the counties they lie in, the largest part first
S = rd('sub.csv', 'latin1'); parts = collections.defaultdict(list)
for r in S:
    if r['SUMLEV'] == '157' and r['STATE'] + r['COUNTY'] in county: parts[r['STATE'], r['PLACE']].append((int(r['POPESTIMATE2025']), county[r['STATE'] + r['COUNTY']]))
T = []
for r in S:
    if r['SUMLEV'] != '162' or int(r['POPESTIMATE2025']) < 1000: continue
    p = sorted(parts[r['STATE'], r['PLACE']], reverse=True); n = bare(r['NAME'])
    c = [k for q, k in p if q > 0][:5]
    if n == 'New York': c = [k for k, l in enumerate(C) if l.split('\t')[1] == 'NY' and l.split('\t')[0] in ('New York County', 'Kings County', 'Queens County', 'Bronx County', 'Richmond County')]
    if n == 'Washington' and r['STNAME'] == 'District of Columbia': c = [k for k, l in enumerate(C) if l.split('\t')[1] == 'DC']
    T.append((int(r['POPESTIMATE2025']), n, abbr[r['STNAME']], c))
T.sort(key=lambda t: (-t[0], t[1]))
put('towns.txt', 'US Census Bureau, Vintage 2025 estimates, public domain', [f"{n}\t{s}\t{p}\t{' '.join(map(str, c))}" for p, n, s, c in T])
# ---- ZIP codes: the county with the largest part of the land of each area, and the places that have a real share of it: a twentieth
# of the land, or a third of the place itself. The one with the largest part comes first, and nothing stands first if that is a small corner
def largest(f, name, geo, whole):
    best = {}
    for r in csv.DictReader(open(f'{dl}/{f}', encoding='utf-8-sig'), delimiter='|'):
        z = r['GEOID_ZCTA5_20']
        if z and r[geo]:
            a = int(r['AREALAND_PART']); best.setdefault(z, []).append((a, r[geo], r[name], int(r[whole])))
    return {z: sorted(v, reverse=True) for z, v in best.items()}
place, cty = largest('zp.txt', 'NAMELSAD_PLACE_20', 'GEOID_PLACE_20', 'AREALAND_PLACE_20'), largest('zc.txt', 'NAMELSAD_COUNTY_20', 'GEOID_COUNTY_20', 'AREALAND_COUNTY_20')
fips = {f[:2]: C[k].split('\t')[1] for f, k in county.items()}
rows, last, group = [], None, []
Z = []
for z in sorted(cty):
    k = cty[z][0]; s = fips.get(k[1][:2])
    if not s: continue
    p = place.get(z, []); n = bare(p[0][2]) if p else ''
    # A place that touches the area with a small corner only does not name it
    if p and p[0][0] * 20 < sum(x[0] for x in cty[z]) and len(p) > 1 and p[0][0] < 200000: n = ''
    land = sum(x[0] for x in cty[z])
    n = ';'.join(dict.fromkeys([n] + [bare(x[2]) for x in p[n != '':] if x[0] and (x[0] * 20 >= land or x[0] * 3 >= x[3])]))
    Z.append((z, s, n, re.sub(r' (County|Parish)$', '', k[2])))
lines = []
for z, s, n, k in Z:
    key = f'{s}\t{n}\t{k}'
    if lines and lines[-1][0][:3] == z[:3] and lines[-1][1] == key: lines[-1][2].append(z[3:])
    else: lines.append([z, key, [z[3:]]])
pre, o = '', []
for z, key, v in lines:
    if z[:3] != pre: pre = z[:3]; o.append('=' + pre)
    o.append(' '.join(v) + '\t' + key)
put('zips.txt', 'US Census Bureau, 2020 ZIP Code Tabulation Areas with places and counties, public domain', o)
# ---- area codes
A, P = {}, collections.defaultdict(collections.Counter)
for l in open(f'{dl}/p1.txt', encoding='utf8'):
    m = re.match(r'1(\d{3})(\d*)\|(.+)', l.strip())
    if not m: continue
    if not m[2]: A[m[1]] = m[3]
    elif ', ' in m[3]: P[m[1]][m[3]] += 1
fixed = {'Washington D.C.': 'District of Columbia', 'Washington State': 'Washington'}
o = []
for c, t in sorted(A.items()):
    towns = [n for n, _ in P[c].most_common(4)]
    # "New York, NY" is a town and its state at once
    m = re.match(r'(.+), ([A-Z]{2})$', t)
    st_ = m[2] if m else fixed.get(t, t); main = m[1] if m else ''
    o.append(f"{c}\t{abbr.get(st_, st_)}\t{';'.join(dict.fromkeys([main] + [x.rsplit(', ', 1)[0] for x in towns]))}")
put('phones.txt', 'libphonenumber, geocoding for +1, Apache License 2.0', o)
# ---- airports
land = {r['code']: r['name'] for r in rd('countries.csv')}
money = set('AED AFN ALL AMD ANG AOA ARS AUD AWG AZN BAM BBD BDT BGN BHD BIF BMD BND BOB BRL BSD BTN BWP BYN BZD CAD CDF CHF CLP CNY COP CRC CUP CVE CZK DJF DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP GMD GNF GTQ GYD HKD HNL HRK HTG HUF IDR ILS INR IQD IRR ISK JMD JOD JPY KES KGS KHR KMF KPW KRW KWD KYD KZT LAK LBP LKR LRD LSL LYD MAD MDL MGA MKD MMK MNT MOP MRU MUR MVR MWK MXN MYR MZN NAD NGN NIO NOK NPR NZD OMR PAB PEN PGK PHP PKR PLN PYG QAR RON RSD RUB RWF SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT TND TOP TRY TTD TWD TZS UAH UGX USD UYU UZS VED VND VUV WST XAF XCD XOF XPF YER ZAR ZMW ZWL'.split())
other = set('SIN COS TAN DNA RNA LCM GCD CPU USA UFO SOS CIA FBI SAT ACT MAX MIN MOD SUM VAR VAT GDP BMI ATP ADP NAN PDF CSV XML SQL AND NOT LOG EXP DEG RAD DAY SUN MON TUE WED THU FRI JAN FEB MAR APR MAY JUN JUL AUG SEP OCT NOV DEC IRR NPV APR APY ETF ROI PIN ISO UTC GMT EST PST CST MST CET BST IST JST'.split())
part = {'AF': 'Africa', 'AN': 'Antarctica', 'AS': 'Asia', 'EU': 'Europe', 'NA': 'North America', 'OC': 'Oceania', 'SA': 'South America'}
short = {'CD': 'DR Congo', 'CG': 'Republic of the Congo', 'CI': 'Ivory Coast', 'MM': 'Myanmar', 'CV': 'Cape Verde', 'VA': 'Vatican City', 'KR': 'South Korea', 'KP': 'North Korea', 'CZ': 'Czech Republic', 'PS': 'Palestine', 'MF': 'Saint Martin', 'FM': 'Micronesia', 'BN': 'Brunei', 'TL': 'East Timor', 'CC': 'Cocos (Keeling) Islands'}
put('lands.txt', 'OurAirports, public domain', [f"{r['code']}\t{short.get(r['code'], r['name'])}\t{part[r['continent']]}" for r in rd('countries.csv') if r['code'] != 'ZZ'])
S = [r for r in rd('airports.csv') if len(r['iata_code']) == 3 and r['scheduled_service'] == 'yes' and r['type'] in ('large_airport', 'medium_airport', 'small_airport')]
rank = {'large_airport': 0, 'medium_airport': 1, 'small_airport': 2}
S.sort(key=lambda r: (r['iata_code']))
def city(r):
    m = re.split(r' ?[(,/]', r['municipality'])[0].strip()
    # The town that is served, where the airport lies in a small place beside it
    return {'NRT': 'Tokyo', 'LIN': 'Milan', 'MXP': 'Milan', 'KUL': 'Kuala Lumpur', 'SZB': 'Kuala Lumpur', 'TPE': 'Taipei', 'IAD': 'Washington', 'EDI': 'Edinburgh', 'SAW': 'Istanbul', 'ATH': 'Athens'}.get(r['iata_code'], m)
# The height of Zhangjiajie is a slip there; the English Wikipedia and OpenFlights have about 700 feet
high = {'DYG': '712'}
put('airports.txt', 'OurAirports, public domain', [f"{r['iata_code']}\t{r['icao_code'] or r['gps_code']}\t{r['name']}\t{city(r)}\t{r['iso_country']}\t{float(r['latitude_deg']):.4f}\t{float(r['longitude_deg']):.4f}\t{high.get(r['iata_code'], r['elevation_ft'])}\t{rank[r['type']]}" for r in S])
one = ''.join(sorted(r['iata_code'] for r in S if r['type'] == 'large_airport' and r['iata_code'] not in money | other))
every = ''.join(sorted(r['iata_code'] for r in S if r['type'] == 'large_airport'))
open(f'{out}/codes.names', 'w').write(one + '\n'); print('large', len(every) // 3, 'alone', len(one) // 3)
