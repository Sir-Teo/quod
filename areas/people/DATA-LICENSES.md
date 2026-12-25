# The data of this area and its licences

`tools/build.py` makes `people.pack`, `offices.txt` and `prizes.txt`, `tools/names.py` the three lists of names. All was fetched on 24 and 25 December 2026.

| File | Source | Licence |
| --- | --- | --- |
| `people.pack` | Wikidata, https://www.wikidata.org: dates, places, professions and short descriptions of people. Dead people with an article in 58 languages or more, holders of the offices and winners of the prizes | CC0 1.0 |
| `offices.txt` | Wikidata; who is in office today was compared with CIA World Leaders, https://www.cia.gov/resources/world-leaders | CC0 1.0; US government work, public domain |
| `prizes.txt` | Nobel prizes: Nobel Prize Outreach, https://api.nobelprize.org, version 2.1. Fields Medal, Abel Prize and Turing Award: Wikidata | CC0 1.0 |
| `first.txt`, `last.txt` | US Census Bureau, Frequently Occurring First Names and Surnames in the 2020 Census | US government work, public domain |
| `years.txt` | US Social Security Administration, names of children by year of birth 1880 to 2017, as in the R package babynames 1.0.1 | CC0 1.0 |
| `inventions.txt` | written for this table, compared with Wikidata | MIT, as the program |
| `firsts.txt` | written for this table, compared with the articles of the English Wikipedia on 25 December 2026; facts and no text were taken | MIT, as the program |

Years were compared with a second source: the short descriptions of the articles in the English Wikipedia, and for the best known 360 people the days in the Integrated Authority File of the German National Library (GND, CC0 1.0). Where two sources contradict each other the date is `about`, only a year, or left out; `tools/build.py` lists the dates put right by hand, with the reason. No text of Wikipedia is in the files.
