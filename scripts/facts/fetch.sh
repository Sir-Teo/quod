#!/bin/sh
# Download the raw files behind crates/quod-facts/data: sh scripts/facts/fetch.sh NEW_EMPTY_DIR
# Licences are in crates/quod-facts/data/DATA-LICENSES.md. A few requests a minute; please keep it so.
set -eu
mkdir -p "$1"
cd "$1"
get() { curl -fsSL -m 120 -A "facts-fetch/1.0" -o "$1" "$2"; sleep 1; }
sparql() { curl -fsS -m 90 -A "facts-fetch/1.0" -H 'Accept: text/csv' --data-urlencode "query=$2" -o "$1" https://query.wikidata.org/sparql; sleep 5; }

get arxiv.pdf https://arxiv.org/pdf/2409.03787
get ciaaw.html https://ciaaw.org/atomic-weights.htm
get ciaaw_abr.html https://ciaaw.org/abridged-atomic-weights.htm
get pubchem.csv https://pubchem.ncbi.nlm.nih.gov/rest/pug/periodictable/CSV
get jpl_phys.html https://ssd.jpl.nasa.gov/planets/phys_par.html
get jpl_sats.html https://ssd.jpl.nasa.gov/sats/phys_par/
get jpl_astro.html https://ssd.jpl.nasa.gov/astro_par.html
get nssdc.html https://nssdc.gsfc.nasa.gov/planetary/factsheet/
get sun.html https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html
get moon.html https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html
get countryInfo.txt https://download.geonames.org/export/dump/countryInfo.txt
get cities15000.zip https://download.geonames.org/export/dump/cities15000.zip
for i in SP.POP.TOTL NY.GDP.MKTP.CD NY.GDP.PCAP.CD NY.GDP.MKTP.PP.CD NY.GDP.PCAP.PP.CD NY.GNP.PCAP.CD NY.GDP.MKTP.KD.ZG SP.DYN.LE00.IN SP.DYN.LE00.FE.IN \
    SP.DYN.LE00.MA.IN SP.DYN.TFRT.IN SP.DYN.CBRT.IN SP.DYN.CDRT.IN SH.DYN.MORT SE.ADT.LITR.ZS SP.URB.TOTL.IN.ZS SL.UEM.TOTL.ZS FP.CPI.TOTL.ZG SI.POV.GINI \
    IT.NET.USER.ZS EN.GHG.CO2.PC.CE.AR5 EG.ELC.ACCS.ZS SH.XPD.CHEX.GD.ZS AG.LND.TOTL.K2 AG.SRF.TOTL.K2 EN.POP.DNST PA.NUS.FCRF; do
    get "wb_$i.json" "https://api.worldbank.org/v2/country/all/indicator/$i?format=json&per_page=20000"
done
sparql el_basic.csv 'SELECT ?e ?eLabel ?z ?sym ?conf ?disc WHERE { ?e wdt:P31 wd:Q11344; wdt:P1086 ?z; wdt:P246 ?sym. FILTER(?z<=118) OPTIONAL{?e wdt:P8000 ?conf} OPTIONAL{?e wdt:P575 ?disc} SERVICE wikibase:label { bd:serviceParam wikibase:language "en". } } ORDER BY ?z'
for x in density:P2054 mp:P2101 bp:P2102 en:P1108; do
    p=${x#*:}
    sparql "elq_${x%:*}.csv" "SELECT ?z ?amt ?lo ?hi ?unit ?rank ?temp ?phase ?ref WHERE { ?e wdt:P31 wd:Q11344; wdt:P1086 ?z; p:$p ?s. ?s psv:$p ?v; wikibase:rank ?rank. ?v wikibase:quantityAmount ?amt; wikibase:quantityUnit ?unit. OPTIONAL{?v wikibase:quantityLowerBound ?lo; wikibase:quantityUpperBound ?hi} OPTIONAL{?s pq:P2076 ?temp} OPTIONAL{?s pq:P515 ?phase} OPTIONAL{?s prov:wasDerivedFrom/pr:P248 ?ref} }"
done
sparql c_cap.csv 'SELECT ?iso ?cL ?capL ?rank ?start ?end ?role WHERE { ?c wdt:P297 ?iso; p:P36 ?s. ?s ps:P36 ?cap; wikibase:rank ?rank. ?c rdfs:label ?cL FILTER(lang(?cL)="en"). ?cap rdfs:label ?capL FILTER(lang(?capL)="en"). OPTIONAL{?s pq:P580 ?start} OPTIONAL{?s pq:P582 ?end} OPTIONAL{?s pq:P518|pq:P3831|pq:P642|pq:P5102 ?r. ?r rdfs:label ?role FILTER(lang(?role)="en")} }'
sparql c_pop.csv 'SELECT ?iso ?p ?t WHERE { ?c wdt:P297 ?iso; p:P1082 ?s. ?s a wikibase:BestRank; ps:P1082 ?p. OPTIONAL{?s pq:P585 ?t} }'
sparql c_area.csv 'SELECT ?iso ?a ?part ?rank WHERE { ?c wdt:P297 ?iso; p:P2046 ?s. ?s psn:P2046/wikibase:quantityAmount ?a; wikibase:rank ?rank. OPTIONAL{?s pq:P518|pq:P1012 ?pt. ?pt rdfs:label ?part FILTER(lang(?part)="en")} }'
