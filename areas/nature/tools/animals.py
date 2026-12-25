"""Makes src/animals.txt from names.tsv and two databases that were given to the public without copyright restrictions:
  Myhrvold and others (2015), Amniote Life History Database, Ecology 96:3109, ESA archives E096-269, Amniote_Database_Aug_2015.csv
  Jones and others (2009), PanTHERIA, Ecology 90:2648, ESA archives E090-184, PanTHERIA_1-0_WR05_Aug2008.txt
Usage: python -I animals.py names.tsv amniote.csv pantheria.txt > ../src/animals.txt
A line: names|latin|class|order|family|weight in g|greatest age in years|days carried|days in the egg|young or eggs at once
Two weights that differ by more than a fifth stand as a range, and are left out when one is more than twice the other. The
greater one of two ages is the record; days and litters that differ are left out."""
import csv, sys
names, amniote, pantheria = sys.argv[1:4]
A, P = {}, {}
for r in csv.DictReader(open(amniote, encoding='latin1')):
    A.setdefault(r['genus'] + ' ' + r['species'], r)
for r in csv.DictReader(open(pantheria, encoding='latin1'), delimiter='\t'):
    P[r['MSW05_Binomial']] = r
def num(r, k):
    try: v = float(r[k])
    except (KeyError, TypeError, ValueError): return None
    return v if v > 0 else None
# Left out by hand. Weights: tame animals, whose breeds differ too much, and two snakes, for which the database holds the largest. Ages: below or above what is known from elsewhere, or
# the same figure twice for two animals. Days: some count the time in which the egg rests, some do not.
DROP = {
    'mass': 'Equus caballus|Sus scrofa|Gallus gallus|Bison bonasus|Ovis aries|Capra hircus|Bos taurus|Eunectes murinus|Python regius',
    'age': 'Corvus corax|Bison bonasus|Bradypus variegatus|Cacatua galerita|Casuarius casuarius|Harpia harpyja|Mirounga angustirostris|Mirounga leonina|Bos taurus|Rattus norvegicus|Cricetus cricetus|Canis lupus|Testudo hermanni|Dromaius novaehollandiae|Ovis aries|'
           'Mus musculus|Mesocricetus auratus|Felis catus|Gallus gallus|Melopsittacus undulatus|Crocodylus porosus|Crocodylus niloticus|Varanus komodoensis|Chelonia mydas|Caretta caretta|Dermochelys coriacea|Orcinus orca|Tursiops truncatus|Balaena mysticetus|Physeter catodon|Lama glama|Vicugna vicugna|Castor fiber|Hylobates lar',
    'gestation': 'Odobenus rosmarus|Zalophus californianus|Mirounga angustirostris|Mirounga leonina|Bison bonasus|Ovis aries|Capra hircus|Bradypus variegatus|Meles meles|Tachyglossus aculeatus|Ornithorhynchus anatinus',
    'incubation': 'Eunectes murinus|Gallus gallus',
}
DROP = {(n, k) for k, v in DROP.items() for n in v.split('|')}
ORDER = {'Cetacea': 'Cetacea, today within Artiodactyla', 'Soricomorpha': 'Eulipotyphla', 'Erinaceomorpha': 'Eulipotyphla'}
def show(x, digits=3): return f'{float(f"{x:.{digits}g}"):.10g}'
for l in open(names, encoding='utf-8'):
    if l.startswith('#') or not l.strip(): continue
    p = l.rstrip('\n').split('\t')
    a, b = A.get(p[1]), P.get(p[1])
    if a is None: print('missing', p[1], file=sys.stderr); continue
    beast = a['class'] == 'Mammalia'
    x, y = num(a, 'adult_body_mass_g'), num(b, '5-1_AdultBodyMass_g')
    mass = '' if x is None else show(x) if not y or max(x, y) <= 1.25 * min(x, y) else '-'.join(map(show, sorted((x, y)))) if max(x, y) <= 2 * min(x, y) else ''
    x, y = num(a, 'maximum_longevity_y'), (num(b, '17-1_MaxLongevity_m') or 0) / 12
    age = '' if x is None or y and max(x, y) > 1.6 * min(x, y) else show(max(x, y))
    def same(k, m, tol, digits):
        x, y = num(a, k), num(b, m)
        return '' if x is None or y and abs(x - y) > tol * max(x, y) else show(x, digits)
    out = [mass, age, same('gestation_d', '9-1_GestationLen_d', .1, 3) if beast else '', '' if beast else same('incubation_d', '', 0, 2), same('litter_or_clutch_size_n', '15-1_LitterSize', .3, 2)]
    out = ['' if (p[1], k) in DROP else v for k, v in zip(['mass', 'age', 'gestation', 'incubation', 'litter'], out)]
    order = 'Rhynchocephalia' if p[1] == 'Sphenodon punctatus' else ORDER.get(a['order'], a['order'])
    print('|'.join([p[0], p[2] if len(p) > 2 else p[1], a['class'], order, a['family']] + out))
