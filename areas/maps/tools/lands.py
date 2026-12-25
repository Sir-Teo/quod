# Makes src/lands.txt from the files of the CIA World Factbook (public domain) and the letters of countries.tsv.
#   python3 -I lands.py <folder with one json file for each country> <countries.tsv> <lands.txt>
# Letters, name, border in km with each neighbour, coast in km, highest point and metres, lowest point and metres, mean metres.
import glob, html, json, re, sys
src, table, out = sys.argv[1:4]
iso, name = {}, {}
for l in open(table, encoding='utf8'):
    if l[0] != '#':
        f = l.rstrip('\n').split('\t'); name[f[0]] = f[2]
        for n in [f[2]] + f[3].split('|'):
            if n: iso[n.lower()] = f[0]
iso.update({'burma': 'MM', 'cote d\'ivoire': 'CI', 'congo, democratic republic of the': 'CD', 'congo, republic of the': 'CG', 'bahamas, the': 'BS', 'gambia, the': 'GM', 'west bank': 'PS', 'gaza strip': 'PS', 'turkey (turkiye)': 'TR',
            'cabo verde': 'CV', 'korea, north': 'KP', 'korea, south': 'KR', 'micronesia, federated states of': 'FM', 'holy see (vatican city)': 'VA', 'sao tome and principe': 'ST', 'saint barthelemy': 'BL', 'curacao': 'CW', 'falkland islands (islas malvinas)': 'FK',
            'saint helena, ascension, and tristan da cunha': 'SH', 'south georgia and south sandwich islands': 'GS', 'pitcairn islands': 'PN', 'british virgin islands': 'VG', 'virgin islands': 'VI', 'macau': 'MO', 'democratic republic of the congo': 'CD', 'republic of the congo': 'CG', 'drc': 'CD', 'uae': 'AE', 'uk': 'GB', 'us': 'US', 'the gambia': 'GM', 'france': 'FR', 'holy see': 'VA', 'congo (brazzaville)': 'CG', 'the dominican': 'DO', 'us naval base at guantanamo bay': '', 'none': '', 'gaza, gaza strip': 'PS'})
plain = lambda t: re.sub(r'\s+', ' ', html.unescape(re.sub(r'<[^>]+>', ' ', t or ''))).strip()
number = lambda t: t.replace(',', '')
rows, odd = {}, []
def point(t, c):
    """'Mont Blanc 4,810' and 'Rhone River delta -2 m'; without what stands in brackets."""
    t = re.sub(r'\([^)]*\)', ' ', plain(t)).split(';')[0]
    m = re.match(r'(.*)\s(-?[\d,.]+)\s*m\b', t) or re.match(r'(.*)\s(-?[\d,.]+)$', t.strip())
    if not m: odd.append((c, t)); return '', ''
    return re.sub('^unnamed', 'an unnamed', re.sub(r'\s+(more than|pre-eruption height was)?\s*', ' ', m[1]).strip(' :,')), number(m[2])
for p in glob.glob(src + '/*.json'):
    j = json.load(open(p, encoding='utf8')); g = j.get('Geography') or {}
    n = plain((((j.get('Government') or {}).get('Country name') or {}).get('conventional short form') or {}).get('text')).lower()
    if n in ('', 'none'): n = plain((((j.get('Government') or {}).get('Country name') or {}).get('conventional long form') or {}).get('text')).lower()
    if p.endswith('nn.json'): n = 'sint maarten'
    c = iso.get(n) or iso.get(n.split(';')[0].split(' (')[0].strip()) or iso.get(re.sub(r'^the ', '', n))
    if not c: odd.append(('?', p[-7:], n)); continue
    border = {}
    for b in re.split(r';|\sand\s(?=Russia)', plain(((g.get('Land boundaries') or {}).get('border countries') or {}).get('text'))):
        m = re.match(r'\s*(.*?)\s*([\d,.]+)\s*km', b)
        if not m:
            if b.strip(): odd.append((c, 'border', b))
            continue
        q = re.sub(r'\([^)]*\)', '', m[1]).strip().lower()
        if q not in iso: odd.append((c, 'border', b)); continue
        if iso[q]: border[iso[q]] = border.get(iso[q], 0) + float(number(m[2]))
    m = re.search(r'([\d,.]+)\s*km', plain((g.get('Coastline') or {}).get('text')))
    e = g.get('Elevation') or {}
    hi, lo = (point((e.get(k) or {}).get('text'), (c, k)) for k in ('highest point', 'lowest point'))
    mean = re.match(r'(-?[\d,]+)\s*m', plain((e.get('mean elevation') or {}).get('text')))
    row = [name[c], ' '.join(f'{a}{v:g}' for a, v in sorted(border.items(), key=lambda x: -x[1])), number(m[1]) if m else '', *hi, *lo, number(mean[1]) if mean else '']
    if c in rows and c == 'PS':
        old = rows[c]; both = {}
        for t in (old[1] + ' ' + row[1]).split(): both[t[:2]] = both.get(t[:2], 0) + float(t[2:])
        row[1] = ' '.join(f'{a}{v:g}' for a, v in both.items()); row[2] = old[2] if old[2] not in ('', '0') else row[2]
        if float(old[4]) > float(row[4]): row[3:5] = old[3:5]
        if float(old[6]) < float(row[6]): row[5:7] = old[5:7]
        row[7] = ''
    rows[c] = row
print(len(rows), 'countries; without a row:', ' '.join(sorted(set(name) - set(rows))))
for x in odd: print(*x)
for a in rows:
    for t in rows[a][1].split():
        back = [u for u in rows.get(t[:2], ['', ''])[1].split() if u[:2] == a]
        if not back or abs(float(back[0][2:]) - float(t[2:])) > 0.02 * float(t[2:]) + 1: print('not the same both ways', a, t, back)
open(out, 'w', encoding='utf8').write('#CIA World Factbook, last edition, February 2026; public domain; read 2026-12-25; made by tools/lands.py\n' + ''.join('\t'.join([c] + rows[c]) + '\n' for c in sorted(rows)))
