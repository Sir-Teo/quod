# The data of this area and its licences

`tools/build.py` makes `events.tsv` from the articles of the English Wikipedia in the dump of 3 December 2026 (https://dumps.wikimedia.org), read on 25 December 2026. `quod-data pack` makes `events.pack` from it.

| File | Source | Licence |
| --- | --- | --- |
| `events.tsv`, `events.pack` | English Wikipedia: dates, places and results from the infoboxes, and the short descriptions of the articles. About 1,200 events, chosen by the number of languages with an article | CC BY-SA 4.0, https://creativecommons.org/licenses/by-sa/4.0/ |
| `tools/events.txt` | written for this table: dates, other names and remarks of some 480 events | MIT, as the program |

**Changed:** dates are brought into one form, links and notes are cut out, texts are cut at the first line. Whoever passes on a changed version of `events.tsv` has to name Wikipedia and keep the licence CC BY-SA 4.0. The code around it stays MIT.

**How the dates were checked.** The 480 events of `tools/events.txt` were written down first and then compared with infobox and text of the article. Where the two did not agree, both were looked at, with Wikidata as a third witness for the 120 or so that had been read from it, and the row was settled by hand; it has a `!` in `tools/events.txt` and a remark that says what is disputed. Of all other events only those are in the table whose infobox and short description name the same years, and their day only if the text of the article names it too. Crimes against one person are left out unless the list by hand has them.

Dates before 15 October 1582 are by the Julian calendar. In countries that changed later, a date is marked `old style` with the other one in brackets; where that was not clear, only the year is given.
