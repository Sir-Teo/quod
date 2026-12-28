# Where the tables of `symmetry` come from

| File | Source | Licence |
|---|---|---|
| `src/groups.txt` | spglib, `database/spg.csv`: names of the 230 space groups after Hermann and Mauguin and after Schoenflies, generators as Hall wrote them, names in other settings. Read on 28 December 2026 | BSD 3-Clause, below |
| `src/crystals.tsv` | Crystallography Open Database, the entries that the table numbers; most of them values of R. W. G. Wyckoff, Crystal Structures 1 (1963). Read on 28 December 2026. Silicon: CODATA 2022, arXiv:2409.03787 | public domain (CC0); CC BY 4.0 |
| `src/molecules.txt` | written for Quod: the usual shapes, with rounded lengths that only the picture uses | MIT, as Quod |

The operations of the space groups, the 17 and the 230 are worked out here and are not copied from the International Tables.

## spglib

```
Copyright (c) 2024, Spglib team

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

* Redistributions of source code must retain the above copyright
  notice, this list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright
  notice, this list of conditions and the following disclaimer in the
  documentation and/or other materials provided with the distribution.
* Neither the name of the <organization> nor the
  names of its contributors may be used to endorse or promote products
  derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL <COPYRIGHT
HOLDER> BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
