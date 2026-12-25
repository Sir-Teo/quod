"""Makes src/optics.txt from files of the refractiveindex.info database (CC0 1.0), one .yml for every medium.

python3 -I optics.py folder > ../src/optics.txt

A line has the names, how the index is worked out, the coefficients, the shortest and the longest wavelength in micrometres,
the temperature in degrees Celsius (empty where the source gives none), and who measured it.
`sum`: n^2 = 1 + c0 + B L^2/(L^2 - C) + ...   `power`: n^2 = c0 + c L^p + ...   `cauchy`: n = c0 + c L^p + ...
`gas`: n = 1 + c0 + B/(C - 1/L^2) + ...   `table`: pairs of wavelength and index, with straight lines between them
"""
import re, sys

MEDIA = [
    ("water", "water;fresh water;distilled water;h2o", "M. Daimon, A. Masumura, Applied Optics 46 (2007) 3811"),
    ("ice", "ice", "S. G. Warren, R. E. Brandt, Journal of Geophysical Research 113 (2008) D14220"),
    ("air", "air", "P. E. Ciddor, Applied Optics 35 (1996) 1566"),
    ("bk7", "glass;crown glass;bk7;n-bk7;optical glass;borosilicate glass", "SCHOTT Zemax catalog 2017-01-20b, N-BK7"),
    ("sf11", "flint glass;dense flint glass;sf11;n-sf11", "SCHOTT Zemax catalog 2017-01-20b, N-SF11"),
    ("silica", "fused silica;quartz glass;silica glass", "I. H. Malitson, Journal of the Optical Society of America 55 (1965) 1205"),
    ("quartz", "quartz;crystal quartz;rock crystal", "G. Ghosh, Optics Communications 163 (1999) 95; the ordinary ray"),
    ("diamond", "diamond;diamonds", "F. Peter, Zeitschrift für Physik 15 (1923) 358"),
    ("sapphire", "sapphire;ruby;corundum", "I. H. Malitson, M. J. Dodge, Journal of the Optical Society of America 62 (1972) 1405; the ordinary ray"),
    ("zirconia", "cubic zirconia;zirconia", "D. L. Wood, K. Nassau, Applied Optics 21 (1982) 2978"),
    ("salt", "salt;rock salt;sodium chloride;nacl;table salt", "H. H. Li, Journal of Physical and Chemical Reference Data 5 (1976) 329"),
    ("fluorite", "fluorite;calcium fluoride;caf2", "I. H. Malitson, Applied Optics 2 (1963) 1103"),
    ("pmma", "acrylic;pmma;plexiglass;plexiglas;perspex;acrylic glass", "N. Sultanova, S. Kasarova, I. Nikolov, Acta Physica Polonica A 116 (2009) 585"),
    ("polycarbonate", "polycarbonate", "N. Sultanova, S. Kasarova, I. Nikolov, Acta Physica Polonica A 116 (2009) 585"),
    ("polystyrene", "polystyrene", "N. Sultanova, S. Kasarova, I. Nikolov, Acta Physica Polonica A 116 (2009) 585"),
    ("cr39", "cr-39;cr39;plastic lens", "PPG Industries, CR-39 Product Bulletin (2006)"),
    ("ethanol", "ethanol;alcohol;ethyl alcohol", "J. Rheims, J. Köser, T. Wriedt, Measurement Science and Technology 8 (1997) 601"),
    ("methanol", "methanol", "K. Moutzouris and others, Applied Physics B 116 (2013) 617"),
    ("glycerol", "glycerol;glycerin;glycerine", "J. Rheims, J. Köser, T. Wriedt, Measurement Science and Technology 8 (1997) 601"),
    ("acetone", "acetone", "J. Rheims, J. Köser, T. Wriedt, Measurement Science and Technology 8 (1997) 601"),
    ("toluene", "toluene", "K. Moutzouris and others, Applied Physics B 116 (2013) 617"),
]
print("# refractiveindex.info database by M. N. Polyanskiy, CC0 1.0, fetched 2026-12-25. Made by tools/optics.py")
for file, names, who in MEDIA:
    t = open(f"{sys.argv[1]}/{file}.yml", encoding="utf-8").read()
    kind = re.search(r"type: (\w+ \w+)", t)[1]
    heat = re.search(r"temperature: ([\d.]+)", t)
    heat = "" if not heat else f"{float(heat[1]) - (273.15 if float(heat[1]) % 1 else 273):g}"
    if kind.startswith("formula"):
        n = int(kind[-1])
        c = re.search(r"coefficients: (.*)", t)[1].split()
        lo, hi = re.search(r"wavelength_range: (.*)", t)[1].split()
        if n == 1:  # the same with C squared
            c = c[:1] + [f"{float(x) ** 2:.9g}" if k % 2 else x for k, x in enumerate(c[1:])]
        how = {1: "sum", 2: "sum", 3: "power", 5: "cauchy", 6: "gas"}[n]
    else:
        rows = [l.split() for l in re.search(r"data: \|\n((?: {8}.*\n?)+)", t)[1].splitlines()]
        rows = [r for r in rows if 0.38 <= float(r[0]) <= 0.8]
        how, c = "table", [f"{float(x):g}" for r in rows for x in r[:2]]
        lo, hi = c[0], c[-2]
    print("\t".join([names, how, " ".join(c), lo, hi, heat, who]))
