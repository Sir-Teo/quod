(* ::Package:: *)
(* A small package for areas *)
BeginPackage["Shapes`"];

ShapeArea::usage = "ShapeArea[shape] gives the area of a shape.";
Describe::usage = "Describe[shape] gives a sentence about a shape.";
Circle2::usage = "Circle2[r] stands for a circle.";
Rect::usage = "Rect[a, b] stands for a rectangle.";
ShapeArea::neg = "The length `1` in `2` is negative.";
Options[Describe] = {"Digits" -> 4, "Unit" -> "cm"};

Begin["`Private`"];

positive[x_?NumericQ] := x >= 0;
positive[_] := True;

ShapeArea[s : Circle2[r_]] := If[positive[r], Pi r^2, Message[ShapeArea::neg, r, s]; $Failed];
ShapeArea[s : Rect[a_, b_]] := Module[{bad},
  bad = Select[{a, b}, ! positive[#] &];
  If[bad === {},
    a b,
    Message[ShapeArea::neg, First[bad], s];
    $Failed
  ]
];
ShapeArea[l_List] := Total[ShapeArea /@ l];

Describe[s_, OptionsPattern[]] := With[{a = ShapeArea[s]},
  If[a === $Failed, "not a shape",
    ToString[Head[s]] <> " with area " <> ToString[N[a, OptionValue["Digits"]]] <> " " <> OptionValue["Unit"] <> "^2"]
];

End[];
EndPackage[];
