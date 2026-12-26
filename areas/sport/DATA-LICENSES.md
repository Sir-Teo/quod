# The data of this area and its licences

`tools/build.py` makes `champions.txt`, `games.txt`, `matches.txt` and `names.txt`. All was fetched on 25 and 26 December 2026. No text and no table of Wikipedia is in these files.

| File | Source | Licence |
| --- | --- | --- |
| `champions.txt` | Wikidata, dump of December 2026: winners of 29 titles, and who came second where it is known | CC0 1.0 |
| | football World Cups, continental championships and scorers: International football results from 1872 to 2026, by Mart Jürisoo, https://github.com/martj42/international_results | CC0 1.0 |
| | Formula One: F1DB, https://github.com/f1db/f1db | CC BY 4.0, https://creativecommons.org/licenses/by/4.0/ |
| | `tools/own.tsv`: single facts looked up by hand, each with its source, among them the losers of the World Series (mlb.com) and of the Stanley Cup (the information of the NHL for the media, 2026) | MIT, as the program |
| `games.txt` | Wikidata: places, days and medals by country, nine rows of ten | CC0 1.0 |
| | `tools/medals.tsv`: what Wikidata lacks or has wrong. The medals of 2022 and 2024 and of some 50 teams of other Games were looked up on olympedia.org (which names no licence: only the numbers of medals were taken, as facts), days of three Games, the Games to come, and the table of 2026 (Xinhua on people.cn, compared with topendsports.com) | MIT, as the program |
| `records.txt` | written for this table, each mark looked up at trackandfieldnews.com, swimmingworldmagazine.com and in the notices of World Athletics; 25 of them are in Wikidata too | MIT, as the program |
| `matches.txt` | International football results from 1872 to 2026, by Mart Jürisoo | CC0 1.0 |
| `names.txt` | names of teams and titles as they are typed, written for this table | MIT, as the program |
| `sports.txt`, `fields.txt` | numbers of the rules of the associations, written for this table | MIT, as the program |

**Changed:** the tables are brought into one form, and names of countries are written in one way. `tools/names.tsv` has the name that a team had at the time; `tools/places.tsv` has towns and countries of stadiums.

**How they were checked.** The former tables, made from Wikipedia, were read as a witness, and every difference was looked at. All champions agree but for the few in `tools/own.tsv`, where Wikidata was wrong. The medal tables without art of 1924 to 1948 are the same in Wikidata and Olympedia, and so are those of 1952, 1960, 1996, 2000 and 2024 as far as Wikidata has them.

Medals that were taken away are gone, as far as decisions were known in December 2026. Medals in art, mountaineering and flying (1912 to 1948) are not counted.
