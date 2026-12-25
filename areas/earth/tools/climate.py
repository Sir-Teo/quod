"""Makes areas/earth/src/climate.txt: months of the towns of crates/quod-facts/data/towns.txt with 50,000 people or more.

climate.py <folder with tasNN.npy, prNN.npy, tasmaxNN.npy, tasminNN.npy, dem.npy, towns.npz> <norm.json> <out>

The .npy files hold the value of the grid cell of every town, read out of CHELSA V2.1 (CC0 1.0), 1981-2010, by range requests;
norm.json the monthly normals 1991-2020 of the NOAA stations (public domain). A town of the United States takes the nearest
station within 20 km that lies about as high.
"""
import json, sys
import numpy as np

folder, stations, out = sys.argv[1:]
T = np.load(folder + '/towns.npz', allow_pickle=True)
get = lambda v: np.stack([np.load(f'{folder}/{v}{m:02d}.npy') for m in range(1, 13)], 1)
mean, rain, high, low = get('tas'), get('pr'), get('tasmax'), get('tasmin')
dem = np.load(folder + '/dem.npy')
S = json.load(open(stations))
at = np.array([[s[2], s[3], s[4]] for s in S])


def code(v):
    """A whole number in as few letters as it takes, as in an encoded polyline."""
    v = v * 2 if v >= 0 else -v * 2 - 1
    o = ''
    while v >= 32:
        o += chr(63 + (v & 31 | 32))
        v >>= 5
    return o + chr(63 + v)


def steps(v):
    return ''.join(code(int(d)) for d in np.diff(np.round(v).astype(int), prepend=0))


rows, off_t, off_p = [], [], []
for i in range(len(T['lat'])):
    # A capital has its people below 0
    if 0 <= T['pop'][i] < 50000 or not np.isfinite(dem[i]) or not np.isfinite(mean[i]).all():
        continue
    lat, lon, name = T['lat'][i], T['lon'][i], ''
    m, p, u, l = mean[i], rain[i], high[i], low[i]
    d = 111.2 * np.hypot(at[:, 0] - lat, (at[:, 1] - lon) * np.cos(np.radians(lat)))
    d = np.where(np.abs(at[:, 2] - dem[i]) > 60, 999, d)
    k = int(d.argmin())
    if d[k] < 20:
        c = lambda v: (np.array(v) - 32) / 1.8
        s = S[k]
        off_t += list(m - c(s[5]))
        off_p.append(p.sum() / (sum(s[8]) * 25.4) - 1)
        m, u, l, p, name = c(s[5]), c(s[6]), c(s[7]), np.array(s[8]) * 25.4, '\t' + s[1].removesuffix(' US')
    head = [round(lat * 100), round(lon * 100), round(float(dem[i]))]
    rows.append((head, ''.join(map(code, head)) + steps(m * 10) + steps((u - m) * 2) + steps((m - l) * 2) + steps(p) + name))
rows.sort()
o, q = np.array(off_t), np.abs(off_p)
print(len(rows), 'towns,', len(off_p), 'of them with a station; the grid is off by', o.mean(), 'K, half of the months by less than', np.median(np.abs(o)), 'nine of ten by', np.quantile(np.abs(o), .9), '; rain half', np.median(q), 'nine of ten', np.quantile(q, .9))
head = ['CHELSA V2.1 climatologies 1981-2010 (Karger et al. 2017), CC0 1.0, taken 2026-12-25',
        'NOAA NCEI, U.S. Climate Normals 1991-2020, v1.0.1, public domain, taken 2026-12-25',
        'height: the GMTED2010 grid behind CHELSA, 1 km']
open(out, 'w').write(''.join(f'#{h}\n' for h in head) + '\n'.join(r[1] for r in rows) + '\n')
