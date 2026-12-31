"""The language: patterns, functions, lists, associations, control. The truths follow from the definitions and were worked out
by hand; where Python has the same operation it did it too."""
from functools import reduce
from itertools import accumulate
from make import *

topic('patterns and rules')
for q, w in [('MatchQ[{4, 4, "z"}, {a_, a_, _String}]', 'True'), ('MatchQ[{1, 2, 3}, {x__, y_} /; x + y == 6]', 'True'),
             ('Cases[{g[1], h[2], g[3, 4], 5}, g[x__] :> {x}]', '{{1}, {3, 4}}'), ('Cases[{{1, {2}}, 3}, _Integer, Infinity]', '{1, 2, 3}'), ('Cases[{3, "b", 4.5, u}, Except[_String]]', '{3, 4.5, u}'),
             ('ReplaceRepeated[p, w_ :> q[w], MaxIterations -> 2]', 'q[q[p]]'), ('{5, 2, 9, 1} //. {a___, b_, c_, d___} /; b > c :> {a, c, b, d}', '{1, 2, 5, 9}'),
             ('ReplaceList[{a, b, c}, {x___, y_, z___} :> {y, {x, z}}]', '{{a, {b, c}}, {b, {a, c}}, {c, {a, b}}}'), ('f[1, 2, 3] /. f[x_, rest__] :> {x, f[rest]}', '{1, f[2, 3]}'),
             ('Replace[{1, 2, {1}}, 1 -> z, {1}]', '{z, 2, {1}}'), ('Count[{a, b, a, c, a}, a]', '3'), ('Position[{x, {y, x}}, x]', '{{1}, {2, 2}}'), ('DeleteCases[{1, a, 2, b}, _Symbol]', '{1, 2}'),
             ('SequenceCases[{1, 2, 5, 6, 9}, {x_, y_} /; y == x + 1]', '{{1, 2}, {5, 6}}'), ('g[x_Integer?EvenQ] := x/2; g[x_Integer] := 3 x + 1; {g[10], g[7]}', '{5, 22}'), ('h[n_, k_: 3] := n^k; {h[2], h[2, 5]}', '{8, 32}'),
             ('k[x_, OptionsPattern[]] := {x, OptionValue["m"]}; Options[k] = {"m" -> 1}; {k[7], k[7, "m" -> 4]}', '{{7, 1}, {7, 4}}')]:
    t(q, 'value ' + w)
topic('mapping and folding')
for q, w in [('Map[f, {{1, 2}, {3}}, {2}]', '{{f[1], f[2]}, {f[3]}}'), ('MapIndexed[f, {a, b}]', '{f[a, {1}], f[b, {2}]}'), ('MapIndexed[f, {{a}, {b, c}}, {2}]', '{{f[a, {1, 1}]}, {f[b, {2, 1}], f[c, {2, 2}]}}'),
             ('MapThread[f, {{{a}, {b}}, {{1}, {2}}}, 2]', '{{f[a, 1]}, {f[b, 2]}}'), ('MapAt[f, {a, b, c, d}, {{1}, {-1}}]', '{f[a], b, c, f[d]}'), ('SubsetMap[Reverse, {p, q, r, s}, {1, 2, 4}]', '{s, q, r, p}'),
             ('Comap[{Total, Length}, {3, 4, 8}]', '{15, 3}'), ('ComapApply[{Plus, Times}, {3, 4}]', '{7, 12}'), ('Through[{Min, Max}[4, 9, 2]]', '{2, 9}'), ('Through[(f + g)[x, y], Plus]', 'f[x, y] + g[x, y]'),
             ('FoldList[Times, 1, {2, 3, 4}]', '{1, 2, 6, 24}'), ('FoldWhile[Plus, 0, {5, 8, 9, 4}, # < 20 &]', '22'), ('FoldWhileList[Plus, 0, {5, 8, 9, 4}, # < 20 &]', '{0, 5, 13, 22}'),
             ('SequenceFold[#1 + 2 #2 + #3 &, {1, 1}, {1, 1}]', '10'), ('NestList[2 # + 1 &, 1, 4]', '{1, 3, 7, 15, 31}'), ('NestWhileList[Floor[#/2] &, 50, # > 3 &]', '{50, 25, 12, 6, 3}'),
             ('NestWhileList[Mod[3 #, 7] &, 1, Unequal, All]', '{1, 3, 2, 6, 4, 5, 1}'), ('NestWhile[# + 1 &, 1, # < 100 &, 1, 5]', '6'), ('FixedPointList[Floor[#/3] &, 30]', '{30, 10, 3, 1, 0, 0}'),
             ('CurryApplied[f, {2, 1}][a][b]', 'f[b, a]'), ('OperatorApplied[f][a][b]', 'f[b, a]'), ('ReverseApplied[f][a, b, c]', 'f[c, b, a]'), ('Composition[f, g, h][x]', 'f[g[h[x]]]'), ('(#1 - #2 &) @@@ {{9, 4}, {3, 8}}', '{5, -5}'),
             ('Outer[Plus, {1, 2}, {10, 20}]', '{{11, 21}, {12, 22}}'), ('Inner[f, {a, b}, {x, y}, g]', 'g[f[a, x], f[b, y]]'), ('Scan[Sow, {4, 5}] // Reap // Last', '{{4, 5}}'), ('ArrayFilter[Max, {1, 5, 2, 4}, 1]', '{5, 5, 5, 4}')]:
    t(q, 'value ' + w)
assert list(accumulate([5, 8, 9])) == [5, 13, 22]
topic('lists')
for q, w in [('Select[{14, 5, 22, 8}, # > 10 & -> "Index"]', '{1, 3}'), ('Select[{4, 7, 10, 13}, OddQ, 1]', '{7}'), ('SelectFirst[{2, 4, 7, 9}, OddQ]', '7'), ('Partition[Range[7], 3, 2]', '{{1, 2, 3}, {3, 4, 5}, {5, 6, 7}}'), ('Partition[Range[5], UpTo[2]]', '{{1, 2}, {3, 4}, {5}}'),
             ('SplitBy[{1, 3, 2, 4, 5}, OddQ]', '{{1, 3}, {2, 4}, {5}}'), ('GatherBy[{"ox", "cat", "ant", "ape", "it"}, StringLength]', '{{"ox", "it"}, {"cat", "ant", "ape"}}'), ('Tally[{b, a, b, c, b}]', '{{b, 3}, {a, 1}, {c, 1}}'), ('SortBy[{{2, z}, {1, y}, {2, a}}, First]', '{{1, y}, {2, a}, {2, z}}'),
             ('TakeWhile[{2, 4, 5, 6}, EvenQ]', '{2, 4}'), ('TakeLargestBy[{"fig", "banana", "kiwi"}, StringLength, 2]', '{"banana", "kiwi"}'), ('Accumulate[{3, -1, 4}]', '{3, 2, 6}'), ('Differences[{1, 4, 9, 16}, 2]', '{2, 2}'), ('Riffle[{a, b, c}, x]', '{a, x, b, x, c}'),
             ('Tuples[{0, 1}, 2]', '{{0, 0}, {0, 1}, {1, 0}, {1, 1}}'), ('Subsets[{a, b, c}, {2}]', '{{a, b}, {a, c}, {b, c}}'), ('Permutations[{1, 1, 2}]', '{{1, 1, 2}, {1, 2, 1}, {2, 1, 1}}'), ('Complement[{a, b, c, d}, {b}, {d}]', '{a, c}'), ('Flatten[{{1, {2, 3}}, {4}}, 1]', '{1, {2, 3}, 4}'),
             ('Range[10][[2 ;; -2 ;; 3]]', '{2, 5, 8}'), ('PadLeft[{7, 8}, 5]', '{0, 0, 0, 7, 8}'), ('RotateLeft[{a, b, c, d}, 3]', '{d, a, b, c}'), ('Ordering[{30, 10, 20}]', '{2, 3, 1}'), ('BlockMap[Total, {1, 2, 3, 4, 5, 6}, 2]', '{3, 7, 11}'), ('Module[{v = {1, 2, 3}}, v[[2]] = x; AppendTo[v, 9]; v]', '{1, x, 3, 9}'), ('Table[i - j, {i, 3}, {j, i}]', '{{0}, {1, 0}, {2, 1, 0}}')]:
    t(q, 'value ' + w)
topic('associations')
for q, w in [('GroupBy[{1, 2, 3, 4, 5, 6}, Mod[#, 3] &, Total]', '<|1 -> 5, 2 -> 7, 0 -> 9|>'), ('Merge[{<|"u" -> 1|>, <|"u" -> 4, "v" -> 2|>}, Total]', '<|"u" -> 5, "v" -> 2|>'), ('KeyMap[ToUpperCase, <|"a" -> 1|>]', '<|"A" -> 1|>'),
             ('AssociationThread[{"p", "q"}, {3, 4}]["q"]', '4'), ('Counts[{x, y, x}]', '<|x -> 2, y -> 1|>'), ('PositionIndex[{a, b, a}]', '<|a -> {1, 3}, b -> {2}|>'), ('KeySort[<|3 -> c, 1 -> a|>]', '<|1 -> a, 3 -> c|>'), ('Lookup[<|"k" -> 1|>, {"k", "n"}, 0]', '{1, 0}'),
             ('Dataset[{<|"n" -> "Ed", "s" -> 4|>, <|"n" -> "Fay", "s" -> 9|>}][Select[#s > 5 &], "n"] // Normal', '{"Fay"}'), ('Query[GroupBy["c"], Total, "v"][{<|"c" -> "r", "v" -> 2|>, <|"c" -> "g", "v" -> 5|>, <|"c" -> "r", "v" -> 6|>}] // Normal', '<|"r" -> 8, "g" -> 5|>'), ('Query[All, "v"][{<|"v" -> 2|>, <|"v" -> 5|>}]', '{2, 5}')]:
    t(q, 'value ' + w)
topic('programs')
for q, w in [('Module[{s = 0}, Do[If[OddQ[i], Continue[]]; s += i, {i, 10}]; s]', '30'), ('Module[{n = 27, c = 0}, While[n != 1, n = If[EvenQ[n], n/2, 3 n + 1]; c++]; c]', '111'), ('Catch[Do[If[i^2 > 50, Throw[i]], {i, 20}]]', '8'), ('Block[{$RecursionLimit = 100}, If[# <= 1, 1, # #0[# - 1]] &[6]]', '720'),
             ('y = 3; g := y^2; Block[{y = 5}, g]', '25'), ('Reap[Sow[1, a]; Sow[2, b]; Sow[3, a], b][[2]]', '{{2}}'), ('Switch[7, _?EvenQ, "even", _?PrimeQ, "prime"]', '"prime"'), ('Which[2 > 3, a, 4 > 3, b]', 'b'), ('Quiet[Check[1/0, "bad"]]', '"bad"'), ('Enclose[Confirm[$Failed, "gone"], #["ConfirmationType"] &]', '"Confirm"'),
             ('With[{n = 4}, Hold[n + 1]]', 'Hold[4 + 1]'), ('ReleaseHold[Hold[2 + 3]]', '5'), ('ToExpression["2^5 + 1"]', '33'), ('Compile[{{x, _Real}}, x^2 + 1][1.5]', '3.25'), ('Timing[Pause[0.4]; 7][[2]]', '7'), ('Timing[Pause[0.4]][[1]] < 0.2', 'True'), ('fib[0] = 0; fib[1] = 1; fib[n_] := fib[n] = fib[n - 1] + fib[n - 2]; fib[100]', '354224848179261915075'),
             ('SetAttributes[q, Listable]; q[{a, b}]', '{q[a], q[b]}'), ('Attributes[Plus]', '{Flat, Listable, NumericFunction, OneIdentity, Orderless, Protected}'), ('RecurrenceTable[{a[n + 1] == 2 a[n] - 1, a[1] == 3}, a, {n, 1, 5}]', '{3, 5, 9, 17, 33}'), ('Function[{x, y}, x^y][3, 4]', '81')]:
    t(q, 'value ' + w)
collatz = lambda n: 0 if n == 1 else 1 + collatz(n//2 if n % 2 == 0 else 3*n + 1)
assert collatz(27) == 111 and reduce(lambda a, b: a*b, range(1, 7)) == 720
topic('asking about the language')
says('Options[NIntegrate]', 'WorkingPrecision', 'law')
says('MemberQ[Options[Plot][[All, 1]], PlotRange]', 'True', 'law')
says('?Sort', 'order || sort', 'law')
says('what does Accumulate do', 'sum || total || running', 'law')
says('Information[Sort, "Usage"]', 'order || sort', 'law')
refuse('Factr[12]', 'law')
