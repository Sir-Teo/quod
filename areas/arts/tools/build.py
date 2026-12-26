"""Makes src/works.tsv from items of Wikidata, and drops what a second source contradicts.

usage: build.py <folder> <people.tsv> <out.tsv>
The folder has: items.jsonl, the wanted claims of each item, one a line, as fetch.py writes them; want.tsv, the items with
the field that they were chosen for, the best known first; names.json, for every item [the title of its English article, its
short description there]; labels.jsonl, items without an article that others point to, as items.jsonl has them.
The second source is the short description in the English Wikipedia, such as "1958 film by Alfred Hitchcock": a year or a maker
that it contradicts is left out. Only facts are compared, and no sentence is taken over.
"""
import collections, json, os, re, sys, unicodedata

here, people, out = sys.argv[1:4]
load = lambda f: [json.loads(l) for l in open(os.path.join(here, f), encoding='utf-8')] if os.path.exists(os.path.join(here, f)) else []
TITLE, SAID = json.load(open(os.path.join(here, 'names.json'), encoding='utf-8'))
want = [l.rstrip('\n').split('\t') for f in ('want.tsv', 'want2.tsv', 'want3.tsv') for l in open(os.path.join(here, f), encoding='utf-8')]
items = {i['q']: i for i in load('items.jsonl')}
LABEL = {i['q']: i['l'] or i['mul'] for i in load('labels.jsonl')}
clean = lambda t: t.replace("\\'", "'").replace('\\"', '"').replace('’', "'").strip()
bare = lambda t: re.sub(r' \([^()]*\)$', '', clean(t))
fold = lambda t: re.sub(r'[^a-z0-9]+', ' ', ''.join(c for c in unicodedata.normalize('NFKD', t.lower().replace('ø', 'o').replace('ł', 'l').replace('đ', 'd').replace('æ', 'ae').replace('œ', 'oe').replace('ß', 'ss')) if not unicodedata.combining(c))).strip()
report = collections.Counter()
dropped = open(os.path.join(here, 'dropped.tsv'), 'w')

LIFE = {}
for l in open(people, encoding='utf-8'):
    f = l.rstrip('\n').split('\t')
    if l[0] != '#' and len(f) > 3:
        y = [re.findall(r'\b(\d{3,4})\b', x.split('(')[0]) for x in f[2:4]]
        LIFE[f[0]] = [int(v[-1]) if v and 'BC' not in x else None for v, x in zip(y, f[2:4])]

def named(q):
    t = TITLE.get(q)
    n = bare(t) if t else clean(LABEL.get(q, ''))
    return '' if n.startswith(('List of', 'Wikipedia:')) else n
def claims(i, p):
    v = i['c'].get(p, [])
    best = [x for x in v if x['r'] == 'p'] or v
    return [x for x in best if x['v'] not in ('somevalue', 'novalue')]
def names(i, *ps, most=99):
    """The names behind some properties, or nothing if one of them has no name that we know."""
    v = []
    for p in ps:
        for x in sorted(claims(i, p), key=lambda x: int((x.get('q', {}).get('P1545') or ['999'])[0]) if (x.get('q', {}).get('P1545') or ['999'])[0].isdigit() else 999):
            n = named(x['v']) if isinstance(x['v'], str) else ''
            if re.search('Fonderie|Foundry', n): continue
            if not n: report['no name ' + p] += 1; v.append(None)
            elif n not in v: v.append(n)
    return v[:most]
def whole(v):
    return ', '.join(v) if v and None not in v else ''
def some(v, most):
    return ', '.join([x for x in v if x][:most])

MONTHS = 'January February March April May June July August September October November December'.split()
def date(x):
    t, precision, calendar = x
    sign, y, m, d = re.match(r'([+-])0*(\d+)-(\d\d)-(\d\d)', t).groups()
    y = int(y)
    bc = ' BC' if sign == '-' else ''
    if precision == 11: return (int(sign + str(y)), int(m), int(d)), f'{int(d)} {MONTHS[int(m) - 1]} {y}{bc}'
    if precision == 10: return (int(sign + str(y)), int(m), 32), f'{MONTHS[int(m) - 1]} {y}{bc}'
    if precision == 9: return (int(sign + str(y)), 13, 32), f'{y}{bc}'
    if precision == 8: return (int(sign + str(y)), 13, 32), f'{y // 10 * 10}s{bc}'
    return None, ''
# The first day in the box of the English article, for the best known works. A day counts if the two sources share it. Of the
# films one in three had another first day there, so a day that was not compared is left out and the year stays
DAYS = dict(l.rstrip('\n').split('\t')[:2] for l in open(os.path.join(here, 'days.tsv'), encoding='utf-8')) if os.path.exists(os.path.join(here, 'days.tsv')) else {}
def day(i, ps, start):
    y = re.fullmatch(r'\d+ [A-Z][a-z]+ (\d{4})', start)
    if not y: return start
    for p in ps:
        for x in claims(i, p):
            if x['v'][1] == 11 and x['v'][0][1:11] == DAYS.get(i['q']): return date(x['v'])[1]
    report['day not shared'] += 1
    return y[1]
def when(i, ps, year):
    """The first day on which it came out, in the year that the second source says, if it says one."""
    v = [date(x['v']) for p in ps for x in claims(i, p)]
    v = sorted([x for x in v if x[0]])
    if not v:
        for p in ps:
            for x in i['c'].get(p, []):
                a, b = [x.get('q', {}).get(k) for k in ('P1319', 'P1326')]
                if a and b and a[0][1] >= 9: return f'between {date(a[0])[1]} and {date(b[0])[1]}'
        return ''
    if year:
        same = [x for x in v if x[0][0] == year]
        near = sorted({x[0][0] for x in v if 0 < abs(x[0][0] - year) <= 2})
        # Often a serial and the book after it, or a festival and the cinemas: both years are said
        if not same and len(near) == 1: report['two years'] += 1; return ' or '.join(map(str, sorted([year, near[0]])))
        if not same:
            report['year contradicted'] += 1; print('year', i['q'], i['l'], year, [x[1] for x in v], sep='\t', file=dropped)
            return ''
        # A year alone comes after its days in the order, so a day is taken where there is one
        return same[0][1]
    if v[-1][0][0] - v[0][0][0] > 1 and ps == ('P577',):
        report['several years'] += 1
        return ''
    between = [[x.get('q', {}).get(k) for k in ('P1319', 'P1326')] for p in ps for x in claims(i, p)]
    for a, b in between:
        if a and b and a[0][1] >= 9 and a != b: return f'between {date(a[0])[1]} and {date(b[0])[1]}'
    return v[0][1]

KINDS = {
    'film': [(r'documentary', 'documentary film'), (r'short (film|animat)|animated short', 'short film'), (r'animated|animation|anime|pixar', 'animated film'), (r'\bfilm|movie', 'film')],
    'series': [(r'miniseries|limited series', 'miniseries'), (r'anime|animated|cartoon', 'animated series'), (r'series|sitcom|soap opera|television (show|program|drama)|tv (show|program)|telenovela|show', 'television series')],
    'book': [(r'short stor(y|ies) collection|collection of short stories|collection of stories', 'collection of stories'), (r'(novel|book|fiction|fantasy|manga) series|series of .*(novels|books)|trilogy|tetralogy|heptalogy|novels by', 'book series'), (r'novella', 'novella'), (r'graphic novel|comic|manga', 'comic'), (r'novel\b', 'novel'), (r'short story|science fiction story', 'short story'), (r'fairy ?tale|folk ?tale', 'fairy tale'), (r'\bplay\b|tragedy|comedy by|drama by|tragicomedy', 'play'), (r'epic poem|\bepic\b', 'epic'), (r'\bpoems?\b|narrative poem|poetry', 'poem'), (r'memoir|autobiograph|diary', 'memoir'), (r"children'?s? (picture )?(book|story|literature)", "children's book"), (r'\bbook|treatise|essay|dialogue|pamphlet|work by|text|manifesto|dictionary|chronicle|philosophical work', 'book')],
    'music': [(r'soundtrack', 'soundtrack album'), (r'\balbum|\bep by|extended play', 'album'), (r'national anthem', 'national anthem'), (r'\bsong|\bsingle\b|carol|hymn|lullaby|nursery rhyme', 'song'), (r'operetta|comic opera', 'operetta'), (r'\boperas?\b|singspiel|music drama', 'opera'), (r'ballet', 'ballet'), (r'\bmusical\b(?! (composition|work|piece|theme|score))', 'musical'), (r'symphon(y|ies)\b', 'symphony'), (r'concert(o|i)s?\b', 'concerto'), (r'sonatas?\b', 'sonata'), (r'requiem|\bmass\b|oratorio|cantata|passion', 'choral work'), (r'compos(ition|ed)|\bsuite\b|overture|waltz|march|bagatelle|nocturne|rhapsody|prelude|orchestral|piano|tone poem|quartet|variations|keyboard|organ|music by', 'composition')],
    'art': [(r'fresco|mural', 'fresco'), (r'painting|portrait|triptych|altarpiece|oil on|polyptych|diptych', 'painting'), (r'sculpture|statue|statuette|bust|figurine|relief|bronze|colossal', 'sculpture'), (r'woodblock|print|engraving|etching|woodcut|lithograph', 'print'), (r'drawing', 'drawing'), (r'photograph', 'photograph'), (r'embroider|tapestry', 'textile'), (r'mosaic', 'mosaic')],
    'character': [(r'character|superhero|supervillain|protagonist|antagonist|fictional|detective|villain|mascot', 'character')],
}
NOT = r'compan(y|ies)|corporation|festival|studio\b|award|franchise|genre|actor|actress|director\b|distributor|broadcaster|channel|network|website|disambiguation|list of|museum|type of|form of|musical form|opera house|instrument|band\b|group\b|person who|biblical|mytholog|goddess|deity|\bgod\b|sword|typographic|manuscript|publisher|magazine|newspaper|library|theatre building|video game|setting|style|movement|technique|legendary|legend\b|folklore|human|sword|religious|fictional (universe|country|planet|city|school|location|place|organi|metal|language|island|weapon|species|creature|substance|land|world)|film series|character class|racial|concept|occupation|term\b|television tower|convention|bible|book of|books? in|gospel|epistle|service|system|database|digital|scripture|programme block|canon|literature of'
MUST = {'film': ('P57', 'P161', 'P58'), 'series': ('P170', 'P580', 'P577', 'P1113', 'P161'), 'book': ('P50', 'P577', 'P571'), 'music': ('P86', 'P175', 'P676', 'P577'), 'art': ('P170', 'P571', 'P276', 'P195'), 'character': ('P170', 'P1441')}
MADE = {'film': ('P57',), 'series': ('P170',), 'book': ('P50',), 'art': ('P170',), 'character': ('P170',)}
# Winners by year from the lists in the English Wikipedia: [prize, year, title, item]. A prize counts if the item has it too
PRIZES = {'Oscar for Best Picture': 'Academy Award for Best Picture', "Palme d'Or": "Palme d'Or", 'Booker Prize': 'Booker Prize', 'Pulitzer Prize for Fiction': 'Pulitzer Prize for Fiction', 'Grammy for Album of the Year': 'Grammy Award for Album of the Year'}
WON = collections.defaultdict(list)
for p, y, t, q in (json.load(open(os.path.join(here, 'prizes.json'), encoding='utf-8'))): WON[q].append((p, y))
METRES = {'Q174728': 0.01, 'Q11573': 1, 'Q174789': 0.001, 'Q3710': 0.3048, 'Q218593': 0.0254}

def size(i):
    v = []
    for p in ('P2048', 'P2049'):
        x = {round(float(x['v'][0]) * METRES[x['v'][1]] * 100, 1) for x in claims(i, p) if isinstance(x['v'], list) and x['v'][1] in METRES}
        # Two sizes are two opinions, or the size with and without a frame
        if len(x) != 1: return ''
        v.append(x.pop())
    if len(v) < 2 or not all(1 <= x < 100000 for x in v): return ''
    say = lambda x: f'{x / 100:g} m' if x >= 1000 else f'{x:g} cm'
    return f'{say(v[0])} high, {say(v[1])} wide'
def number(i, p, units=None):
    x = {float(x['v'][0]) for x in claims(i, p) if isinstance(x['v'], list) and (units is None or x['v'][1] in units)}
    return int(max(x)) if len(x) == 1 else sorted(x)

rows, taken = [], set()
for q, field, count, about in want:
    i = items.get(q)
    said = clean(SAID.get(q, '') or about)
    low = said.lower()
    title = clean(TITLE.get(q, '')) or clean((i or {}).get('l', ''))
    if not i or q in taken or not title or title.startswith(('List of', 'Wikipedia', 'Lists of', 'Category', 'Portal')): continue
    types = {named(x['v']) for x in claims(i, 'P31')}
    if types & {'Film', 'Animated film', 'Television film'} and field in ('book', 'music', 'character', 'series'): field = 'film'
    elif types & {'Television series', 'Animated television series', 'Miniseries'}: field = 'series'
    if types & {'Human', 'Business', 'Musical form', 'Music genre', 'Literary genre', 'Film genre', 'Stock character'} or not any(p in i['c'] for p in MUST[field]): report['no work'] += 1; continue
    kind = next((k for r, k in KINDS[field] if re.search(r, low)), None)
    if field == 'music' and kind in ('composition', 'musical', 'song'): kind = next((k for k in ('symphony', 'sonata', 'concerto') if k in title.lower().split(' (')[0].split()), kind)
    if not kind or re.search(NOT, low) and not re.search(r'national anthem|band\b.* (album|song)|(album|song|single) by|film by|novel by', low): report['no kind ' + field] += 1; continue
    if kind == 'film' and types & {'Animated film', 'Animated feature film'}: kind = 'animated film'
    if field == 'film' and 'P57' not in i['c']: continue
    classical = kind in ('operetta', 'opera', 'ballet', 'musical', 'symphony', 'concerto', 'sonata', 'choral work', 'composition', 'national anthem')
    makers = names(i, *(MADE.get(field) or (('P86',) if classical else ('P175',))))
    year = re.search(r'\b(1[0-9]{3}|20[0-2][0-9])\b', re.sub(r'\b\d{4}s|in \d{4}|set in.*', '', low))
    year = int(year[1]) if year and not re.search(r'\d{4}\s*[–-]\s*\d', low) else None
    # Or the title has it: "Gladiator (2000 film)"
    if not year and (y := re.search(r'\((\d{4}) [^()]*\)$', title)): year = int(y[1])
    by = whole(makers)
    # "by Alfred Hitchcock": the maker has to be among them
    who = re.search(r"\b(?:directed by|written by|created by|by) ((?:the )?[A-Z][^,;()]*)", re.sub(r'(?i)based on.*|produced by.*', '', said))
    if who and by and not re.search('Disney|Studio|Animation|Pixar|Pictures|Entertainment|Wachowskis|brothers|Brothers|Sanrio|Nintendo|Marvel|DC ', who[1]):
        have = set(fold(by).split())
        if not have & {w for w in fold(who[1]).split() if len(w) > 2 and w not in ('the', 'and', 'for')} and fold(who[1]) not in fold(by):
            other = fold(', '.join(x for x in names(i, 'P175', 'P86', 'P676', 'P58', 'P170', 'P57') if x))
            report['maker contradicted'] += 1; print('maker', q, title, by, said, sep='\t', file=dropped)
            if not have & set(other.split()) or field not in ('music',): by = ''
    if field == 'art' and re.search(r'attributed|unknown|workshop|disputed', low): by = ''
    ps = ('P580', 'P577') if field == 'series' else ('P577',) if field == 'film' else ('P577', 'P571', 'P1191') if field == 'music' else ('P571',) if field == 'art' else ('P577', 'P571')
    if field == 'series' and claims(i, 'P580'): ps = ('P580',)
    # A book that was begun in one year came out in another, so the year it was begun counts only if the second source has it
    if kind == 'play': ps = ('P571',) if i['c'].get('P571') else ps
    elif field == 'book': ps = ('P577',) if claims(i, 'P577') or not year else ('P571',)
    start = '' if field == 'character' else day(i, ps, when(i, ps, year))
    # Nobody paints after death. Books and films may still come out
    y = re.search(r'\d{3,4}', start)
    if by and y and 'BC' not in start:
        for m in by.split(', '):
            born, died = LIFE.get(m, (None, None))
            if born and int(y[0]) < born + 5 or died and int(y[0]) > died + (1 if field == 'art' else 60):
                report['maker not alive'] += 1; print('alive', q, title, m, start, born, died, sep='\t', file=dropped)
                # An old song has been sung by many since: the singer goes and the year stays
                if field == 'music' and not classical: by = ''
                else: start = ''
                break
    r = dict(kind=kind, by=by, start=start)
    if field == 'series':
        e = [date(x['v']) for x in claims(i, 'P582')]
        r['end'] = max(e)[1] if e and all(x[0] for x in e) else ''
        s, n = number(i, 'P2437'), number(i, 'P1113')
        r['long'] = ', '.join([f'{s} season' + 's' * (s != 1)] * (isinstance(s, int) and s > 0) + [f'{n} episode' + 's' * (n != 1)] * (isinstance(n, int) and n > 0)) if r['end'] else ''
    if field == 'film':
        m = number(i, 'P2047', ('Q7727',))
        r['long'] = f'{m} min' if isinstance(m, int) and 1 <= m < 900 else f'{int(m[0])} to {int(m[-1])} min' if isinstance(m, list) and m and m[-1] - m[0] <= 12 and m[0] > 1 else ''
    if field == 'book':
        n = number(i, 'P6570')
        r['long'] = f'about {n} words' if isinstance(n, int) and n > 500 else ''
    if field == 'art':
        r['size'], r['of'], r['place'] = size(i), some(names(i, 'P186'), 3).lower(), ''
        for p in ('P276', 'P195'):
            now = [x for x in i['c'].get(p, []) if 'P582' not in x.get('q', {}) and isinstance(x['v'], str) and x['v'] in TITLE and not re.search('Collection|Department|National Museums', TITLE[x['v']])]
            now = [x for x in now if x['r'] == 'p'] or now
            if now and not r['place']: r['place'] = named(now[0]['v'])
    if field in ('film', 'series'): r['cast'] = some(names(i, 'P161'), 8)
    if field == 'film': r['wrote'], r['music'] = whole(names(i, 'P58')), whole(names(i, 'P86'))
    if field == 'music' and not classical: r['wrote'] = whole(names(i, 'P86', 'P676')) if kind == 'song' else ''
    if field == 'music' and classical: r['wrote'] = whole(names(i, 'P676'))
    if field != 'character' and field != 'art':
        r['country'] = some(names(i, 'P495'), 3) if field in ('film', 'series') else ''
        r['tongue'] = some(names(i, 'P364') or names(i, 'P407'), 3).replace(' language', '')
        r['genre'] = some([n and re.sub(r' (film|fiction|music|novel|series)s?$', '', n.lower()) for n in dict.fromkeys(names(i, 'P136'))], 3)
    if field == 'character': r['in'] = some(names(i, 'P1441'), 4)
    prizes, oscars = [], 0
    given = [(named(x['v']) if isinstance(x['v'], str) else '', [int(t[0][1:5]) for t in x.get('q', {}).get('P585', []) if t[1] >= 9]) for x in i['c'].get('P166', [])]
    for p, y in WON[q]:
        ours = [ys for n, ys in given if n == PRIZES[p]]
        if not ours: report['prize not in Wikidata'] += 1; print('prize', q, title, p, y, sep='\t', file=dropped); continue
        # The list has the year of the films, people ask for that of the ceremony
        if p.startswith('Oscar'): y = next((d for ys in ours for d in ys if d in (y, y + 1) and d > 1929), y + 1)
        elif p.startswith('Palme') and not any(y in ys for ys in ours): continue
        prizes.append(f'{p} {y}')
    oscars = sum(n.startswith('Academy Award for') for n, _ in given)
    r['oscars'] = oscars
    r['prizes'] = ', '.join(prizes)
    r.update(q=q, title=bare(title), full=title, field=field, count=int(count), also=[clean(a) for a in [i['l'], i['mul'], *i['a']] if a])
    if field == 'book' and not by and kind not in ('epic', 'fairy tale', 'poem', 'play'): report['book of nobody'] += 1; continue
    if not (by or start or r.get('in')): report['nothing known'] += 1; continue
    rows.append(r); taken.add(q)
json.dump(rows, open(os.path.join(here, 'rows.json'), 'w'), ensure_ascii=False)
print(len(rows), collections.Counter(r['kind'] for r in rows).most_common()); print(report.most_common(40))

# ---------- the table ----------
# How many Oscars: the count of Wikidata only where the list of films with one says the same number
page = os.path.join(here, 'oscars.tsv')
OSCARS = {(fold(t), int(y)): int(n) for t, y, n in (l.rstrip('\n').split('\t') for l in open(page, encoding='utf-8'))} if os.path.exists(page) else {}
def oscars(r):
    if r['field'] != 'film': return ''
    y = re.search(r'\d{4}', r['start'])
    n = next((OSCARS[k] for d in (0, 1, -1) if y and (k := (fold(r['title']), int(y[0]) + d)) in OSCARS), None)
    if n is None: return ''
    # Wikidata has often forgotten one; the few films with the most were looked up in that list by themselves
    if n >= 8: return str(n)
    if n != r['oscars']: report['oscars differ'] += 1; print('oscars', r['q'], r['title'], r['oscars'], n, sep='\t', file=dropped); return ''
    return str(n)
# Titles that say something else as well, found by asking the program without this area: they need "film" or a year with them
KNOWN = set("""Statue of Liberty|Garfield|Great Sphinx of Giza|Statue of Unity|Manneken Pis|The Raven|Peanuts|127 Hours|A Trip to the Moon|The Motherland Calls|The Death of Socrates|Spring Temple Buddha|About Schmidt|Fahrenheit 9/11|A Separation|21 Grams|Seven Pounds|The Lobster|The Seagull|48 Hrs.|An Education|5 Centimeters per Second|The Death of Stalin|9½ Weeks|8½|The Frogs|4 Minutes|African Renaissance Monument|Finlandia|Homo Deus|Angel of the North|From the Earth to the Moon|History of the Peloponnesian War|A Doll's House|Black or White|Eleven Minutes|Ushiku Daibutsu|The Planets|12 × 5|The Wasps|A Moveable Feast|Paris Street; Rainy Day|2666|The Eel|Elephant|My Number One|A Fable|Seventeen Seconds|Eight Days a Week|3 Words|The Silkworm|Metro 2034|The Golden Volcano|What Is Enlightenment?|Kubla Khan|Life of Galileo""".split('|'))
count = collections.Counter(fold(r['title']) for r in rows)
keys, lines = set(), []
# The size of the panel; most books give that of the painted part (English Wikipedia, article Mona Lisa)
SIZES = {'Q12418': '79.4 cm high, 53.4 cm wide; many books say 77 cm by 53 cm'}
for r in rows:
    y = re.search(r'\d{3,4}(?:0s)?', r['start'])
    long = f"{r['title']} ({y[0] + ' ' if y else ''}{r['kind']})"
    safe = r['full'] == r['title'] and count[fold(r['title'])] == 1 and r['title'] not in KNOWN and len(re.sub('[^A-Za-z]', '', r['title'])) > 3 and (' ' in r['title'] or r['field'] != 'music')
    key = r['title'] if safe else long
    if key in keys: key = f"{r['title']} ({y[0] + ' ' if y else ''}{r['kind']}, {(r['by'] or r['q']).split(', ')[0]})"
    if key in keys: continue
    keys.add(key)
    also = [a for a in dict.fromkeys(r['also']) if fold(a) != fold(r['title']) and len(fold(a)) > 3 and len(a) < 60 and '|' not in a and a.isascii()][:6]
    # A character is meant by its bare name if no work of that name is better known
    names = r['title'] if r['field'] == 'character' and ' ' in r['title'] and not safe and r['title'] not in KNOWN and next(x for x in rows if fold(x['title']) == fold(r['title'])) is r else ''
    f = [key, names, *[r.get(k, '') for k in ('kind', 'by', 'start', 'end', 'long', 'cast', 'wrote', 'music', 'country', 'tongue', 'genre')], SIZES.get(r['q'], r.get('size', '')), r.get('of', ''), r.get('place', ''), r.get('in', ''), r['prizes'], oscars(r), '|'.join(also)]
    lines.append('\t'.join(x.replace('\t', ' ') for x in f))
HEAD = ['WorkKind:Text:kind of work', 'WorkMaker:Text:maker', 'WorkStart:Text:year of creation', 'WorkEnd:Text:last episode', 'WorkLength:Text:length of the work', 'WorkCast:Text:leading actors', 'WorkWriters:Text:writers', 'WorkMusic:Text:film music', 'WorkCountry:Text:country of production', 'WorkLanguage:Text:original language', 'WorkGenre:Text:genre', 'WorkSize:Text:size,dimensions,width and height,measurements', 'WorkMaterial:Text:painting material', 'WorkPlace:Text:museum,whereabouts', 'WorkOrigin:Text:appearances', 'WorkPrizes:Text:awards,prizes', 'WorkOscars:Text:oscar count', 'OtherTitles:Text:other titles,alternative title']
with open(out, 'w', encoding='utf-8') as f:
    f.write('#edition\t2026-12\n#source\tWikidata\tCC0 1.0\t2026-12-25\n' + '\t'.join(['key', 'names'] + HEAD) + '\n')
    f.writelines(l + '\n' for l in lines)
print(len(lines), 'rows,', sum(' (' not in l.split('\t')[0] for l in lines), 'by their title alone;', report.most_common(40))
