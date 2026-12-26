# The data of this area and its licences

`tools/build.py` makes `events.tsv` from Wikidata, dump of December 2026 (https://dumps.wikimedia.org/wikidatawiki/), read on 25 December 2026, and from the list by hand beside it. `quod-data pack` makes `events.pack` from it.

| File | Source | Licence |
| --- | --- | --- |
| `events.tsv`, `events.pack` | Wikidata: dates, places, the bigger event around an event, and the short descriptions. Some 1,160 events, chosen by the number of languages with an article | CC0 1.0 |
| `tools/events.txt` | written for this table: dates, other names, winners and remarks of some 490 events. Where Wikidata does not say a date, the row names the page in which it was looked up | MIT, as the program |

**What was here before.** Until December 2026 the table was made from the infoboxes of the English Wikipedia (CC BY-SA 4.0). Nothing of its text is left: descriptions are those of Wikidata, remarks are our own. The former table was only read as a witness, to see where the two differ.

**How the dates were checked.** A day in `tools/events.txt` stays if Wikidata has it too or if its row names a source: governments and archives (history.state.gov, archives.gov, nasa.gov), museums, encyclopaedias and newspapers. Every other event has only as much of its date as Wikidata and the former table share; where they had nothing in common, the event was left out, 52 in all. A row with `!` has a remark that says what is disputed. Who won stands only in the list by hand. Crimes against one person are left out unless that list has them.

Dates before 15 October 1582 are by the Julian calendar. In countries that changed later, a date is marked `old style` with the other one in brackets; where that was not clear, only the year is given.
