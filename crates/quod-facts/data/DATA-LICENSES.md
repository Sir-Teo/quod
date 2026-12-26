# Data in this directory: where it comes from and its terms

The Rust code of `quod-facts` is MIT. The data here is not covered by that licence: each file
keeps the terms of its source, listed below. `facts.pack`, `latest.pack`, `cities.pack` and `history.pack` are the same data in a
compact form (made by `scripts/facts/pack.py`), so the same terms apply to them, and to any program or web page
that contains it. A program that shows these facts should show the attributions too;
`quod_facts::sources()` returns them.

Everything was retrieved on 2026-12-23, unless a line says otherwise.

| File | Source | Terms |
|---|---|---|
| `constants.tsv` | P. J. Mohr, D. B. Newell, B. N. Taylor, E. Tiesinga, "CODATA Recommended Values of the Fundamental Physical Constants: 2022", <https://arxiv.org/abs/2409.03787> | CC BY 4.0 |
| `constants.tsv` (rows marked `si`) | SI Brochure, 9th edition, BIPM, <https://www.bipm.org/en/publications/si-brochure> | CC BY 4.0 |
| `constants.tsv` (rows marked `iau`) | Definitions by the International Astronomical Union, <https://www.iau.org> | definitions, quoted as facts |
| `elements.tsv`, atomic weights | IUPAC Commission on Isotopic Abundances and Atomic Weights, standard atomic weights 2024, <https://ciaaw.org/atomic-weights.htm> | individual figures quoted as facts with their source; the page itself, © CIAAW, is not copied |
| `elements.tsv`, columns `*_wikidata`, configurations | Wikidata, <https://www.wikidata.org> | CC0 1.0 |
| `elements.tsv`, columns `*_pubchem`, families, states, discovery years | PubChem periodic table, US National Library of Medicine, <https://pubchem.ncbi.nlm.nih.gov/periodic-table/> | NCBI places no restrictions on the use or distribution of its data; it can't vouch for rights claimed by those who submitted data |
| `planets.tsv` (rows marked `jpl`, `jplsat`, `jplastro`) | NASA/JPL Solar System Dynamics, <https://ssd.jpl.nasa.gov/planets/phys_par.html> | NASA material, free to use with credit. Courtesy NASA/JPL-Caltech |
| `planets.tsv` (rows marked `nssdc`) | Planetary Fact Sheets, D. R. Williams, NASA Goddard Space Flight Center, <https://nssdc.gsfc.nasa.gov/planetary/factsheet/> | US government work, public domain |
| `latest.tsv`, `history.tsv` | The World Bank: World Development Indicators, <https://data.worldbank.org> | CC BY 4.0 |
| `countries.tsv`, `cities.tsv` | GeoNames, <https://www.geonames.org> (`countryInfo.txt`, `cities15000.zip`) | CC BY 4.0 |
| `towns.txt` | GeoNames, <https://www.geonames.org> (cities1000 and cities15000), as carried by the Python package geonamescache 3.0.2 | CC BY 4.0 |
| `countries.tsv`, columns `*_wikidata` | Wikidata, <https://www.wikidata.org> | CC0 1.0 |
| `../src/unions.rs` | European Union, EU countries, <https://european-union.europa.eu/principles-countries-history/eu-countries_en>, years of joining, read on 2026-12-26 | CC BY 4.0 |
| `areas/solutions/src/substances.tsv` | written for Quod, compared with PubChem and Wikidata; a few names neither lists were checked by hand | MIT, like the code |
| `../tests/truth/worldbank.tsv` (tests only, not in the program) | The World Bank: World Development Indicators, <https://data.worldbank.org>, a random selection of figures as published | CC BY 4.0 |
| `../tests/truth/molar.tsv` (tests only) | sums of the atomic weights above, made by `scripts/facts/make_truth.py` | figures quoted as facts |

CC BY 4.0: <https://creativecommons.org/licenses/by/4.0/>. CC0 1.0: <https://creativecommons.org/publicdomain/zero/1.0/>.
None of these organisations endorses Quod.

## Changes made

CC BY asks for changes to be stated.

* CODATA: a selection of the tables, copied from the paper's text, with names and units written in plain characters.
* World Bank: 27 indicators, only World Bank indicators whose own metadata says CC BY 4.0. The latest figure of each is
  rounded to the digits shown by `build_tsv.py`; the yearly history of 13 of them from 1960 is rounded to three to five significant digits.
  Regional and income groups are left out, except the world and the European Union.
* GeoNames: a selection of columns; cities of 100,000 people or more and capitals; coordinates rounded to 0.01 degree.
  `towns.txt` has the towns of 15,000 people or more and the smaller ones with fifteen names or more, plus 27 places people
  travel to; a town that is listed twice within half a degree is there once.
* NASA: units changed to km, kg, K, °C and g/cm^3; no figure recomputed.
* Dropped from Wikidata's figures: a boiling point of silver that repeated its melting point, and an
  electronegativity of helium that isn't on Pauling's scale. Dropped from the World Bank's: Turkmenistan's
  exchange rate, which is in a manat replaced in 2009.
* Changed in GeoNames: Bulgaria's currency (the euro since 2026-01-01, as Wikidata and the European Central Bank say),
  and five borders. Taken out: Albania-Serbia (that border is Kosovo's, listed on its own) and Cuba-United States
  (the Guantanamo Bay base). Added: Botswana-Zambia, and China's with Hong Kong and Macao.

## Deliberately not used

NIST Standard Reference Data (its terms restrict reuse), including the ionization energies that PubChem takes from it,
and OpenStreetMap (its share-alike licence would bind the whole pack).

## Rebuilding

    sh scripts/facts/fetch.sh RAW_DIR
    pdftotext -layout RAW_DIR/arxiv.pdf paper.txt
    python3 -I scripts/facts/build_constants.py paper.txt crates/quod-facts/data/constants.tsv
    python3 -I scripts/facts/build_tsv.py RAW_DIR crates/quod-facts/data
    python3 -I scripts/facts/pack.py crates/quod-facts/data

`substances.tsv` is edited by hand. The tests check that these files hold exactly these tables.
