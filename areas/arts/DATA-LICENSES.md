# The data of this area and its licences

| File | Source | Licence |
| --- | --- | --- |
| `works.pack`, and `shared.bin` with sums of its titles | Wikidata, https://www.wikidata.org, fetched on 25 and 26 December 2026: makers, years, lengths, sizes, places and prizes of works and characters with articles in many languages | CC0 1.0 |

`tools/fetch.py` fetches the items one by one and slowly, `tools/build.py` makes `works.tsv` from them, and `quod-data pack areas/arts/src/works.tsv` the pack.

Makers and years were compared with a second source, the short descriptions of the articles in the English Wikipedia. What the two do not share is left out; where the years are one or two apart, both are said. Days were compared with the first day in the box of the English article for 585 of the best known works and stand only where they are the same; elsewhere the year stands alone. The number of Oscars stands only where the count in Wikidata is that of the English article List of Academy Award-winning films (read on 25 December 2026); for the few films with eight and more the number was looked up there, because Wikidata has forgotten some. Facts and no text were taken from Wikipedia.

The forms and metres of poems in `verse.rs` were written for this program after the articles of the forms in the English Wikipedia, read on 25 December 2026.
