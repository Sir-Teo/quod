# The data of this area and its licences

`tools/build.py` made the tables from files fetched on 24 to 26 December 2026. Each table names its source in its first line; `stars.txt`, `deep.txt`, `moons.txt`, `small.txt` and `others.txt` are the parts of `things.txt`, in this order.

| File | Source | Licence |
| --- | --- | --- |
| `stars.txt` | IAU Catalog of Star Names, 4 April 2022, compared with the list of 25 December 2026 at https://exopla.net/star-names/modern-iau-star-names/, where the names are now (the page says that the names are free to use, its texts CC BY): names, constellations, brightness; Wikidata: distance, spectrum, temperature, size, mass | CC BY 4.0; CC0 1.0 |
| `constellations.txt`, `figures.txt` | d3-celestial by Olaf Frohn: names, places, lines, stars; areas worked out from the borders of N. G. Roman, 1987, CDS VI/42 | BSD 3-clause, below; free data of the CDS |
| `deep.txt` | NASA, Hubble's Messier Catalog; Wikidata for rows with `w`; kinds and names of d3-celestial | public domain; CC0 1.0; BSD 3-clause |
| `moons.txt`, `small.txt` | NASA/JPL Solar System Dynamics, Small-Body Database, Horizons; the periods of the moons of Jupiter to Neptune from the Planetary Satellite Fact Sheets of NASA, nssdc.gsfc.nasa.gov | NASA data, free to use with credit |
| `others.txt` | NASA, pages on the Sun, the dwarf planets and the Milky Way; IAU 2015 Resolution B3 | public domain |
| `exoplanets.txt` | Open Exoplanet Catalogue, state of October 2023 | MIT, below |
| `launches.txt`, `missions.txt` | General Catalog of Artificial Space Objects, J. C. McDowell, planet4589.org/space/gcat; what the missions did: NASA | CC BY 4.0; public domain |

Shower dates in `src/showers.rs`: longitudes of the Sun of the IAU Meteor Data Center, figures of NASA. Paths of the probes in `src/flights.rs`: a square fitted to JPL Horizons, 2015 to 2030, right to 0.05 au.

Distances of Hadar, Spica, Bellatrix and Saiph are from their Hipparcos parallax, because the value in Wikidata was in doubt. The distance of Alpha Centauri is from the parallax in arXiv 1610.06185. Where two sources contradict each other much, the figure is left out.

**Second sources.** Distances of stars were compared with the Hipparcos catalogue (CDS I/311), the moons with the fact sheets of NASA, and the planets of other stars with exoplanet.eu: a figure far from the one there is left out. Nothing was copied from exoplanet.eu.

## d3-celestial

Copyright (c) 2015, Olaf Frohn
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## Open Exoplanet Catalogue

Copyright (C) 2012 Hanno Rein

Permission is hereby granted, free of charge, to any person obtaining a copy of this database and associated scripts (the "Database"), to deal in the Database without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Database, and to permit persons to whom the Database is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Database.
A reference to the Database shall be included in all scientific publications that make use of the Database.

THE DATABASE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE DATABASE OR THE USE OR OTHER DEALINGS IN THE DATABASE.
