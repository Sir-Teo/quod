#!/usr/bin/env -S quod --file
(* A script of about a hundred lines that uses most of the language *)
Needs["Shapes`"];

(* 1. the package *)
Print[Describe[Circle2[2]]];
Print[Describe[Rect[2, 3], "Digits" -> 2, "Unit" -> "m"]];
Print[Quiet[ShapeArea[Rect[-1, 3]]]];
Print[Check[ShapeArea[Circle2[-2]], "caught", ShapeArea::neg]];

(* 2. recursion with memory *)
fib[0] = 0;
fib[1] = 1;
fib[n_Integer?Positive] := fib[n] = fib[n - 1] + fib[n - 2];
Print["fib: ", Table[fib[k], {k, 0, 12}]];

(* 3. a loop *)
collatz[n_] := Module[{x = n, steps = 0},
  While[x != 1,
    x = If[EvenQ[x], x/2, 3 x + 1];
    steps++
  ];
  steps
];
Print["collatz: ", collatz /@ {1, 7, 27}];

(* 4. associations *)
sales = {
  <|"who" -> "Ann", "city" -> "Rome", "n" -> 3|>,
  <|"who" -> "Bob", "city" -> "Oslo", "n" -> 5|>,
  <|"who" -> "Cid", "city" -> "Rome", "n" -> 4|>
};
byCity = GroupBy[sales, #city &, Total[#n & /@ #] &];
Print["cities: ", byCity];
Print["best: ", First[Keys[ReverseSort[byCity]]]];
KeyValueMap[Print[#1, " -> ", #2] &, KeySort[byCity]];

(* 5. strings *)
words = StringSplit["the quick brown fox jumps over the lazy dog and the cat"];
counts = Counts[words];
Print["the: ", counts["the"], ", none: ", Lookup[counts, "cow", 0]];
Print[StringRiffle[Capitalize /@ Take[words, 3], "-"]];
caesar[s_String, k_] := StringReplace[s, c : LetterCharacter :>
   FromCharacterCode[Mod[First[ToCharacterCode[c]] - 97 + k, 26] + 97]];
Print[caesar["hello", 3], " ", caesar[caesar["hello", 3], -3]];

(* 6. patterns and rules *)
simplify[e_] := e //. {
   Log[a_ b_] :> Log[a] + Log[b],
   Log[a_^n_] :> n Log[a]
};
Print[simplify[Log[x^2 y]]];
Print[Cases[{1, "a", 2.5, x, 3}, _Integer | _Real]];
Print[Replace[{1, 2, 3}, n_?OddQ :> n^2, {1}]];

(* 7. leaving early *)
firstBig[l_] := Catch[Scan[If[# > 10, Throw[#]] &, l]; None];
Print[firstBig[{1, 5, 12, 20}], " ", firstBig[{1, 2}]];
{sum, {parts}} = Reap[Sum[Sow[k^2]; k^2, {k, 4}]];
Print[sum, " ", parts];
Print[TimeConstrained[While[True], 0.05, "too long"]];

(* 8. options *)
Options[power] = {"Exponent" -> 2, "Sign" -> 1};
power[x_, opts : OptionsPattern[]] := OptionValue["Sign"] x^OptionValue["Exponent"];
Print[{power[3], power[3, "Exponent" -> 3], power[2, FilterRules[{"Sign" -> -1, "Color" -> 5}, Options[power]]]}];

(* 9. matrices and calculus *)
m = {{2, 1}, {1, 3}};
Print["det: ", Det[m], ", inverse: ", Inverse[m]];
Print[LinearSolve[m, {3, 4}] == {1, 1}];
f[x_] := x^3 - 3 x;
Print["critical points: ", x /. Solve[f'[x] == 0, x]];
Print["area: ", Integrate[f[x], {x, 0, 1}]];

(* 10. held code *)
SetAttributes[twice, HoldAll];
twice[e_] := (e; e);
i = 0;
twice[i++];
Print[i, " ", Hold[1 + 1], " ", ReleaseHold[Hold[1 + 1]]];

(* 11. failures and tests *)
half[n_] := Enclose[ConfirmBy[n, EvenQ]/2, "not even" &];
Print[half[4], " ", half[5]];
report = TestReport[{
   VerificationTest[1 + 1, 2],
   VerificationTest[StringLength["abc"], 3],
   VerificationTest[First[{}], 1]
}];
Print[report["TestsSucceededCount"], " passed, ", report["TestsFailedCount"], " failed"];

(* 12. what the packages of the program add *)
Print[RowReduce[{{1, 2}, {3, 4}}], " ", FactorInteger[360], " ", D[Sin[x]^2, x]];
Do[If[k == 2, Continue[]]; Print[k], {k, 3}];
Print[Once[Print["once"]; 3] + Once[Print["once"]; 3]];
Format[money[n_]] := "$" <> ToString[n];
Print[money[5], " ", Row[{"a", 2, z}], " ", HoldForm[1 + 1]];
Print[ToString[FullForm[1/2 + z^2]], " ", TeXForm[Sqrt[z]/2]];
all = TestReport["tests.wlt"];
Print[#["TestID"] -> #["Outcome"] & /@ Values[all["TestResults"]]];
Print[$ScriptCommandLine[[2 ;;]]];
If[report["TestsFailedCount"] > 0, Exit[3]];
Print["never here"];
