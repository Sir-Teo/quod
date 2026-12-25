"""Makes ../src/isotopes.txt from nubase_4.mas20.txt (NUBASE2020): python3 -I isotopes.py nubase.txt > ../src/isotopes.txt

Every ground state, and every isomer that lives a second or longer. A # says that a figure was estimated from its
neighbours, > and < that it is a limit."""
import sys

SECONDS = dict(ys=1e-24, zs=1e-21, fs=1e-15, ps=1e-12, ns=1e-9, us=1e-6, ms=1e-3, s=1, m=60, h=3600, d=86400, y=3.2e7,
               ky=3.2e10, My=3.2e13, Gy=3.2e16, Ty=3.2e19, Py=3.2e22, Ey=3.2e25, Zy=3.2e28, Yy=3.2e31)
SECONDS['as'] = 1e-18
LATER = {'Ba-130': '1', 'Xe-124': '11'}
print("""#edition\tNUBASE2020
#source\tF. G. Kondev, M. Wang, W. J. Huang, S. Naimi, G. Audi, The NUBASE2020 evaluation of nuclear physics properties, Chinese Physics C 45 (2021) 030001\tCC BY 3.0\t2026-12-23
#isotope\tmass excess, keV\tits error\thalf-life\tunit\tits error\tspin and parity\tyear of discovery\tdecays, and IS for the share in nature, in percent""")
for l in open(sys.argv[1]):
    if l.startswith('#'):
        continue
    l = l.rstrip('\n').ljust(209)
    a, z, i = int(l[0:3]), int(l[4:7]), l[7]
    s = l[16].strip()
    symbol = l[11:16].strip().lstrip('0123456789')
    half, unit, err = l[69:78].strip(), l[78:80].strip(), l[81:88].strip()
    if i != '0':
        if s not in ('m', 'n', 'p', 'q', 'r', 'x') or i in '89':
            continue
        try:
            long = half == 'stbl' or float(half.strip('<>~#')) * SECONDS[unit] >= 1
        except (ValueError, KeyError):
            long = False
        if not long:
            continue
    # Elements without a name when it was printed do not occur in this edition, but unnamed ones would
    name = f"{symbol}-{a}" if symbol != 'n' else 'n'
    if z == 0 and a > 1:
        continue
    if i != '0':
        name += 'm' + ('' if i == '1' else i)
    half = half.replace('stbl', 'stable').replace('p-unst', 'unbound')
    modes = [m.strip() for m in l[119:209].split(';') if m.strip()]
    seen = [m for m in modes if not m.endswith('?')]
    # NUBASE writes "stable" for two whose decay is known: Ba-130 from old minerals, by its own remark near 1 Zy, and
    # Xe-124 as seen by the XENON detector, 1.1e22 years (Physical Review C 106, 2022, 024328)
    if name in LATER:
        half, unit, err = '~' + LATER[name], 'Zy', ''
        seen.append('2EC=100')
    row = [name, l[18:31].strip(), l[31:42].strip(), half, unit, err, l[88:102].split('T=')[0].strip().rstrip('*'), l[114:118].strip(), ';'.join(seen or modes[:1])]
    print('\t'.join(row).rstrip('\t'))
