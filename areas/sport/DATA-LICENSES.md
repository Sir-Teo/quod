# The data of this area and its licences

`tools/build.py` makes `champions.txt`, `games.txt`, `records.txt`, `matches.txt` and `names.txt`. All was fetched on 25 December 2026.

| File | Source | Licence |
| --- | --- | --- |
| `champions.txt` | English Wikipedia, lists of champions of 29 titles | CC BY-SA 4.0, https://creativecommons.org/licenses/by-sa/4.0/ |
| `games.txt` | English Wikipedia, medal tables of all Olympic Games, their hosts and dates | CC BY-SA 4.0 |
| `records.txt` | English Wikipedia, lists of world records in athletics and swimming | CC BY-SA 4.0 |
| `matches.txt` | International football results from 1872 to 2026, by Mart Jürisoo, https://github.com/martj42/international_results | CC0 1.0 |
| `names.txt` | names of teams and titles as they are typed, written for this table | MIT, as the program |
| `sports.txt`, `fields.txt` | numbers of the rules of the associations, written for this table and compared with the articles of Wikipedia on 25 December 2026; facts and no text were taken | MIT, as the program |

**Changed:** the tables are brought into one form, notes are cut out, names of countries are written in one way. Whoever passes on a changed version of `champions.txt`, `games.txt` or `records.txt` has to name Wikipedia and keep the licence CC BY-SA 4.0. The code around them stays MIT.

**How they were checked.** Every medal table was added up and compared with its last row. The numbers of titles were counted again from the lists and compared with the numbers in the articles. The finals of the football World Cups were compared with `matches.txt`.

Medal tables follow the articles: medals that were taken away are gone, and the competitions in art of 1912 to 1948 are counted where the article counts them.
