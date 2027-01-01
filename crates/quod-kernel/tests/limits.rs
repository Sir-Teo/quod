//! A program ends soon after its time is up, whatever it is doing. Units cannot promise that: only the clock can, and it is
//! asked only by what charges the meter. So every function of the table is run here on something large. Time is that of the
//! processor, so that it does not matter what else the machine does.
use quod_kernel::{Kind, Registry};
use quod_num::work::Limits;
use std::sync::Arc;
use quod_num::Busy;
use std::time::Duration;

const CLOCK: Duration = Duration::from_millis(150);
/// How much later the end may be. It has to hold without optimisation.
const LATE: Duration = Duration::from_millis(1000);

/// The clock for programs that ask for one.
struct Clock(Busy);
impl quod_kernel::Outside for Clock {
    fn seconds(&self) -> Option<f64> {
        Some(self.0.took().as_secs_f64())
    }
    fn read(&self, _: &str) -> Result<String, String> {
        Ok("(* a file *)\nBeginPackage[\"a`\"]\nx=1\ny=x+1\nEndPackage[]".into())
    }
}
fn all(t: &[&str]) {
    after("0", t.iter());
}
/// Every program of `t` after `first`, which may take its time.
fn after<'a>(first: &str, t: impl Iterator<Item = &'a &'a str>) {
    let mut bad = vec![];
    for src in t {
        let mut k = quod_kernel::session();
        k.lend_outside(Arc::new(Clock(Busy::start())));
        assert!(k.input(first).unwrap().value().is_ok());
        for l in src.split('\n') {
            let e = quod_expr::parse(l).unwrap_or_else(|e| panic!("{l}: {}", e.msg));
            let start = Busy::start();
            let own = start.clone();
            let lim = Limits { bytes: Some(1 << 30), late: Some(Arc::new(move || own.took() > CLOCK)), ..Default::default() };
            let r = k.answer(&e, lim);
            // Writing the result down is not part of the evaluation, but a person waits for it too.
            r.show();
            let t = start.took();
            if t > CLOCK + LATE {
                bad.push(format!("{l}: {t:?}"));
            }
            if let Err(r) = r.value() {
                assert_eq!(r.kind, Kind::Budget, "{l}: {}", r.text);
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
const NUMBERS: &[&str] = &[
    "s=0;Do[s=s+a[i],{i,30000}]",
    "s=1;Do[s=s*a[i],{i,30000}]",
    "f[x_]:=f[x+x*a];f[1]",
    "s=0;Do[s=s+1/i^30,{i,300000}]",
    "x=3;While[True,x=x*x-1]",
    "x=3^200001;While[True,{Sqrt[x^2+1],x>x+1,Abs[-x],EvenQ[x]}]",
    "x=2^300000;While[True,x=(x+1)/(x-1)]",
    "3^3000000",
    "1/3^3000000+x",
    "x=3^1000000;y=2^900000+1;While[True,{x/y,Sqrt[x],x/y>1/3}]",
    "x=1.5;While[True,x=Sin[x]+Cos[x]+Exp[-x^2]+Log[2+x^2]-Subtract[x,1]/Divide[x,3]+Minus[x]]",
    "l=Table[i+0.5,{i,30000}];While[True,Sqrt[l*l]]",
    "p=1;Do[p=p*(x+i),{i,30000}];While[True,p/.x->1]",
    "t=x;While[True,t=(t+1)^2;Integrate[t,x]]",
    "t=x+y;While[True,t=(t+x)*(t+z);Simplify[(t-1)/(t+1)]]",
    "t=0;Do[t=t+a[i],{i,1000}];While[True,Simplify[t/x]]",
    "x=3^20001;While[True,{Mod[x^2,x+7],Quotient[x^3,x-1],GCD[x+1,x^2-1],LCM[x,x+2],Floor[x/7],Ceiling[x/7],Round[x/7],IntegerPart[x/7],FractionalPart[x/7]}]",
    "n=10^30;While[True,n=n+1;{PrimeQ[n^3+2],OddQ[n],Boole[EvenQ[n]],IntegerQ[n/3],NumberQ[n],NumericQ[Sqrt[n]]}]",
    "n=1;While[True,n=2*n;{N[Pi,n],N[Sin[1]+ArcTan[2]+Gamma[1/3],n]}]",
    "t=1;While[True,t=t+Sqrt[2+t];{N[t,30],Floor[t],Sign[t-3],UnitStep[t-3],Max[t,3,Pi],Min[t,E]}]",
    "z=1;While[True,z=z+Rational[1,3];{Complex[z,z^2],2*z+3*I+x/.Complex[a_,b_]->Complex[b,a]}]",
    "z=1;While[True,z=(z+I)^2/3;{Re[z],Im[z],Conjugate[z],Arg[z],Abs[z],Surd[-27,3],CubeRoot[z]}]",
    "t=x;While[True,t=t+Pi*n+ArcSin[x]/2;{Sin[t],Sinc[t],Cos[t],Tan[t],Cot[t],Sec[t],Csc[t]}]",
    "t=x;While[True,t=t+I*n;{Sinh[t],Cosh[t],Tanh[t],Coth[t],Sech[t],Csch[t]}]",
    "t=x;While[True,t=t^2/2+Sqrt[3];{ArcSin[t],ArcCos[t],ArcTan[t],ArcCot[t],ArcSec[t],ArcCsc[t],ArcTan[t,x]}]",
    "t=x;While[True,t=t^2/2+Sqrt[3];{ArcSinh[t],ArcCosh[t],ArcTanh[t],ArcCoth[t],ArcSech[t],ArcCsch[t]}]",
    "l=Table[i/7,{i,100000}];While[True,{Total[l],Max[l],Min[l]}]",
];
const ALGEBRA: &[&str] = &[
    "n=1;While[True,n=n*2;{Factorial[n],Factorial2[n],Gamma[n/2],Binomial[3*n,n]}]",
    "t=x;While[True,t=t+1/(t+1);{Sign[t],Re[t],Im[t],Conjugate[t],Arg[t],ComplexExpand[Re[(x+I*y)^5*t]],Max[t,x,3],Min[t,x]}]",
    "Expand[(a+b+c+d+e+f)^60]",
    "ExpandAll[Sin[(a+b+c+d)^40]*(a-b)^50]",
    "t=x;While[True,t=1/(t+y)+z/(t-y);{Together[t],Cancel[t],Numerator[t],Denominator[t],Exponent[t,x],PolynomialQ[t,x],Variables[t]}]",
    "p=Expand[(x+y+z+1)^20];While[True,{Collect[p,x],Coefficient[p,x,3],CoefficientList[p,{x,y}],Exponent[p,z],FactorTerms[2*p],Variables[p]}]",
    "n=1;While[True,n=n+1;{p=Expand[(x+y+2)^n],q=Expand[(x-y^2+1)^n]};{PolynomialGCD[p*(x+z),q*(x+z)],PolynomialLCM[p,q],Resultant[p,q,x],Discriminant[p+q,x]}]",
    "n=1;While[True,n=2*n;{p=x^n+3*x+1,q=x^3+7*x+2};{PolynomialQuotient[p,q,x],PolynomialRemainder[p,q,x],PolynomialMod[p,7]}]",
    "n=1;While[True,n=n+1;{TrigExpand[Sin[n*x+y]*Cos[n*y]],TrigReduce[(Sin[x]+Cos[y])^n]}]",
    "t=x;While[True,t=t^2*y^z*(x+1);{PowerExpand[Log[t]+Sqrt[t]],LogExpand[Log[t]],LogCombine[Log[t]+Log[x]+y]}]",
    "Simplify[Expand[(Sin[x]+Cos[x]+a+b)^12]]",
    "FullSimplify[Expand[(Sin[x]+Cos[y]+E^x+Log[z])^6]/(1+Tan[x])]",
    "t=Sin[x];While[True,t=t^2+Cos[2*x]*Log[x+t];{Simplify[t],FullSimplify[t,x>0],LeafCount[t]}]",
    "FullSimplify[Sum[Sqrt[i]*Sin[i*x],{i,60}]]",
    "t=x;While[True,t=Abs[t-1]+Max[t,y];PiecewiseExpand[t]]",
    "t=0;Do[t=Piecewise[{{t+i,a[i]>0}},i],{i,3000}];PiecewiseExpand[t]",
    "While[True,Refine[{Element[(n^2+n)/2,Integers],Mod[n^3,7],(-1)^(n*(n+1))},Element[n,Integers]&&n>3]]",
    "Factor[x^900-1]",
    "Factor[x^300+x^2+1]",
    "Factor[Expand[(x^40+y+1)*(x^30+y^30+z)*(z^10-x+3)]]",
    "p=1;Do[p=p/(x+i^2*y),{i,40}];Apart[p,x]",
    "n=1;While[True,n=n+1;Apart[1/(x^n-1)]]",
    "t=Sin[x];While[True,t=t*Cos[x+y]+Sin[y]^2;{TrigFactor[t],TrigToExp[t],ExpToTrig[E^t],FunctionExpand[Sin[Pi/64]*t+Gamma[x+3]]}]",
    "p=True;Do[p=p&&a[i]+a[i+1]>i,{i,300}];While[True,Refine[Abs[a[1]+a[7]]+Floor[a[3]/2],p]]",
];
const LISTS: &[&str] = &[
    "l=Range[300000];While[True,Length[Map[g,l]]]",
    "l=Range[300000];While[True,Fold[Plus,0,l]]",
    "l=Table[g[i],{i,30000}];While[True,{l===Table[g[i],{i,30000}],l[[1]],l/.x->1,h[l]}]",
    "While[True,Catch[Throw[Range[100000]]]]",
    "Nest[{#,#,1}&,x,10^9]",
    "Table[Table[i,{i,1000}],{j,1000000}]",
    "While[True,Sum[g[i],{i,30000}]]",
    "s={};Do[s={s,x/x},{i,100000}];While[True,s=s/.x->x+1]",
    "s=0;Do[s=s+c[i]/c[i],{i,100000}]",
    "l=Table[a[i]->i,{i,3000}];While[True,Table[a[i],{i,3000}]/.l]",
];
/// Searches for patterns, and functions that look through large expressions.
const SEARCHES: &[&str] = &[
    "While[True,MatchQ[Range[30],{a___,b___,c___,d___,e___,q_,q_}]]",
    "SetAttributes[f,Orderless];f[a___,b___,c___,x_,x_]:=1;f@@Range[200]",
    "SetAttributes[f,{Flat,Orderless}];f[x_,y_,z_,x_]:=1;f@@Range[200]",
    "SetAttributes[f,Flat];f[x_,y_,z_,x_]:=1;f@@Range[300]",
    "MatchQ[Range[60],{OrderlessPatternSequence[a__,b__,c__],x_,x_}]",
    "MatchQ[Range[3000],{(x_|y_)..,1}]",
    "MatchQ[Range[300],{Longest[a___],Shortest[b___],c:Repeated[_,{2,5}],a___}]",
    "l=Range[300000];While[True,{Cases[l,_?EvenQ],Count[l,x_/;x>3],Position[l,_Symbol],DeleteCases[l,_Integer],FreeQ[l,q],MemberQ[l,q],FirstCase[l,q],FirstPosition[l,q]}]",
    "l=Table[a[i]->i,{i,30000}];While[True,{Table[a[i],{i,3000}]/.Dispatch[l],Replace[Table[a[i],{i,3000}],l,{1}]}]",
    "l=Table[a[i,x_]->x,{i,3000}];While[True,Table[a[i,i],{i,3000}]/.l]",
    "Range[300000]//.n_Integer:>n+1",
    "x//.x->g[x]",
    "Range[100000]//.{a___,b_,c___,d_,e___}/;b>d:>{a,d,c,b,e}",
    "ReplaceList[Range[3000],{a___,b___,c___}->{b}]",
    "MatchQ[Table[i->i,{i,3000}],KeyValuePattern[{0->_,_->_}]]",
    "Attributes[h]={Flat,Orderless,OneIdentity};h[a_.,b_.,c_.,a_]:=1;h@@Range[100]",
    "t=Nest[g[#,#]&,x,40];While[True,Cases[t,_g,Infinity]]",
    "t=Nest[g[#,1]&,x,100000];While[True,{Position[t,x],Replace[t,x->y,Infinity]}]",
];
const PROGRAMS: &[&str] = &[
    "Do[f[i,x_]=i,{i,100000}]",
    "f[{a___,b_,c___,d_,e___}]:=1/;b+d==0;f[Range[30000]]",
    "f[x_]:=1/;x>i;s=0;Do[s=s+f[a[i]],{i,30000}]",
    "f[x_,y_]:=f[{x,y},{y,x}];f[1,2]",
    "Do[f[i]=i,{i,3000}];While[True,f[u]]",
    "f[x_]:=2/;x>3;While[True,g[Table[f[u+i],{i,1000}]]]",
    "While[True,With[{y=x},Function[z,z+y]][1];Module[{y=x},y];Block[{y=x},y]]",
    "s=1;While[True,s=If[u>s,s+1,s]]",
    "r=Hold[1];While[True,r=Hold[Evaluate[r]];ReleaseHold[r]]",
    "f[x_]:=Return[g[x]];While[True,f[1]&&f[2]||Not[f[3]]]",
    "While[True,Do[If[i>3,Break[],Continue[]],{i,10}]]",
    "While[True,Assuming[x>0,{Abs[x*y],x+y==1,x+y!=1,x<y,x<=y,x>=y,Element[x*y,Reals],ConditionalExpression[1,y>x]}]]",
    "f[g[x_]]^=x;f[g[x_]]^:=x+1;g/:h[g[x_]]:=x;g/:h[g[x_]]=x+1;While[True,h[g[f[g[1]]]]]",
    "Do[f[i][x_]=i,{i,100000}]",
    "i=0;While[True,i++;++i;i--;--i;i+=2;i-=1;i*=2;i/=2]",
    "For[i=0,i>-1,i++,Which[i<0,1,i>=0,2];Switch[i,-1,a,_Symbol,b,_,c]]",
    "While[True,Product[i,{i,1000},{j,3}]]",
    "Table[i+j+k,{i,1000},{j,i},{k,j}]",
    "While[True,{Check[1/0,2],Quiet[1/0],Identity[3],Composition[Identity,Head][x],RightComposition[Head,AtomQ][x],UnsameQ[a,b],TrueQ[a],Head[a],AtomQ[a]}]",
    "While[True,x=1;Clear[x];x=2;ClearAll[x];x=3;Remove[x];x=4;x=.;f[1]=2;f[1]=.;g/:f[g]=2;g/:f[g]=.]",
    "While[True,SetAttributes[f,Flat];Attributes[f];ClearAttributes[f,Flat];Protect[f];Unprotect[f]]",
    "Do[f[i]=i;f[i][1]=i;g/:f[g[i]]=i,{i,3000}];v=1;While[True,{OwnValues[v],DownValues[f],SubValues[f],UpValues[g],ValueQ[f[2]]}]",
    "Options[f]=Table[a[i]->i,{i,3000}];f[OptionsPattern[]]:=OptionValue[a[7]];While[True,f[];Options[f];SetOptions[f,a[1]->2];FilterRules[{a[1]->2},Options[f]]]",
    "Default[f]=3;f[x_.]:=x;f::a=\"no\";While[True,{f[],Default[f],f::a,MessageName[f,\"b\"],Message[f::a,1]}]",
    "While[True,Catch[Throw[1,a],a];Do[Return[1,Do],{i,3}]]",
    "While[True,PrimeQ[2^607-1]]",
    "n=10^40;While[True,n=n+1;FactorInteger[n]]",
    "While[True,Clear[\"zz*\"]]",
    "p=True;Do[p=p&&a[i]>i,{i,3000}];While[True,Assuming[p,Sqrt[a[1]^2]]]",
];
/// The data functions, each on something large: the first lines say on what.
const FLAT: &str = "l=Range[200000];r=l+0.5;m=Partition[l,3];q=Table[mix[i],{i,30000}];b=Join[l,l];";
const DATA: &[&str] = &[
    "Apply[g,l]\nApply[Plus,l]\nMapApply[g,m]\nMapIndexed[g,l]\nMapThread[g,{l,l}]\nMap[g,m,{2}]\nScan[g,l]\nThread[g[l,l]]\nThrough[q[x]]",
    "Select[l,#>5&]\nSelect[r,g]\nSelectFirst[l,#<0&]\nTakeWhile[l,#>0&]\nLengthWhile[l,#>0&]\nAllTrue[l,#>0&]\nAnyTrue[l,#<0&]\nNoneTrue[l,#<0&]\nPick[l,l,7]",
    "Identity[l]\nComposeList[q,x]\nNest[g,x,300000]\nNestList[g,x,3000]\nNestWhile[#+1&,1,#>0&]\nNestWhileList[#+1&,1,#>0&]\nFixedPoint[#+1&,1]\nFixedPointList[#+1&,1]\nFoldList[Plus,l]\nFold[g,l]",
    "Array[g,300000]\nArray[g,{1000,1000}]\nInner[Times,l,l,Plus]\nOuter[Times,l,l]\nOuter[g,l,l]\nTuples[l,3]\nTuples[{0,1},60]\nSubsets[l]\nSubsets[Range[24]]\nPermutations[Range[12]]\nPermutations[l,{2}]\nSubsequences[l]",
    "First[l]\nLast[l]\nRest[l]\nMost[l]\nTake[l,-7]\nDrop[l,7]\nPrepend[l,x]\nAppend[q,x]\nInsert[l,x,7]\nDelete[l,7]\nReplacePart[l,7->x]\nReplacePart[l,Thread[l->0]]\nMapAt[g,l,7]\nExtract[m,Partition[Take[l,9999],1]]\nExtract[l,Partition[l,1]]",
    "While[True,AppendTo[l,1];PrependTo[q,1];l[[3]]=x]\nas=<||>;Do[AssociateTo[as,i->i],{i,300000}]\nDo[KeyDropFrom[as,i],{i,300000}]\nDo[as[i]=l,{i,300000}]\nt=\"\";Do[t=t<>\"ab\",{i,300000}]",
    "Join[l,q]\nCatenate[m]\nFlatten[m]\nFlatten[m,{{2,1}}]\nPartition[l,7,1]\nPartition[l,2000,1]\nTakeList[l,ConstantArray[1,200000]]\nTakeDrop[l,7]\nSplit[l]\nSplitBy[l,EvenQ]\nSplit[l,#1<#2&]",
    "Gather[l]\nGatherBy[l,EvenQ]\nGather[l,#1==#2&]\nTally[b]\nTally[l,#1==#2&]\nDeleteDuplicates[b]\nDeleteDuplicates[l,#1==#2&]\nDeleteDuplicatesBy[l,EvenQ]\nDuplicateFreeQ[l]\nCountDistinct[b]",
    "Union[b,q]\nIntersection[l,b]\nComplement[b,l]\nSymmetricDifference[l,q]\nSubsetQ[b,l]\nContainsAll[b,l]\nContainsAny[l,q]\nContainsNone[l,q]\nContainsOnly[l,b]\nContainsExactly[l,b]",
    "Reverse[l]\nRotateLeft[l,7]\nRotateRight[l,7]\nRiffle[l,x]\nTranspose[m]\nPadLeft[l,10^6]\nPadRight[l,10^6,{1,2}]\nPadRight[l,10^12]\nArrayReshape[l,{1000,200}]\nBlockMap[g,l,3]",
    "Dimensions[m]\nArrayDepth[m]\nListQ[m]\nVectorQ[l,EvenQ]\nMatrixQ[m]\nMatrixQ[m,EvenQ]\nArrayQ[m]\nDepth[m]\nLevel[m,{-1}]\nLevel[m,Infinity]\nPosition[m,7]\nPosition[m,{_,_,_}]\nFirstPosition[l,-1]",
    "Sort[Reverse[l]]\nSort[q]\nSort[l,Greater]\nSort[l,#1>#2&]\nReverseSort[l]\nSortBy[l,-#&]\nReverseSortBy[q,h]\nOrdering[r]\nOrder[l,b]\nOrderedQ[l]\nTakeLargest[l,7]\nTakeSmallest[r,7]\nTakeLargestBy[l,-#&,7]\nTakeSmallestBy[l,-#&,7]\nMaximalBy[l,-#&]\nMinimalBy[l,-#&]",
    "Total[l]\nTotal[q]\nTotal[m]\nTotal[m,2]\nMean[l]\nMedian[r]\nVariance[l]\nVariance[1/l]\nStandardDeviation[r]\nAccumulate[l]\nAccumulate[q]\nDifferences[l]\nDifferences[q,300]\nRatios[l]\nMovingAverage[l,3]\nMovingAverage[l,3000]",
    "Max[l]\nMin[q]\nMax[Table[a[i]-a[i+1],{i,3000}]]\nMinMax[r]\nClip[l,{3,7}]\nRescale[l]\nBinCounts[l]\nBinCounts[l,{0,1,1/10^9}]\nBinLists[l,{0,200001,100}]\nCommonest[b]\nNearest[l,7]\nNearest[m,{1,2,3},5]",
    "Range[10^12]\nRange[0,1,1/10^6]\nConstantArray[0,{1000,1000}]\nConstantArray[0,10^12]\nUnitVector[10^6,3]\nUnitVector[10^12,3]\nIntegerDigits[3^1000000]\nIntegerDigits[3^1000000,2]\nIntegerDigits[7,2,10^12]\nFromDigits[l]\nFromDigits[q,x]\nIntegerString[3^1000000,16]\nIntegerLength[3^1000000]\nDigitCount[3^1000000]\nIntegerReverse[3^1000000]\nRomanNumeral[Range[3999]]",
    "Dot[m,Transpose[m]]\nh=Table[Table[1/(i+j),{j,120}],{i,120}]\nDet[h]\nInverse[h]\nLinearSolve[h,Range[120]]\nMatrixPower[h,1000]\nRowReduce[h]\nNullSpace[h]\nMatrixRank[h]\nTr[h]\nNorm[h,1]\nNorm[l]\nNormalize[l]\nCross[Rest[Range[4]]^100000,{1,2,3}]\nKroneckerProduct[h,h]\nDet[Array[a,{6,6}]]\nInverse[Array[a,{5,5}]]",
    "h=Table[1/(i+j),{i,90},{j,90}]\nPseudoInverse[h]\nLeastSquares[h,Range[90]]\nOrthogonalize[h]\nQRDecomposition[h]\nLUDecomposition[h]\nCholeskyDecomposition[h]\nMatrixExp[Table[If[j>i,a[i,j],0],{i,40},{j,40}]]\nConjugateTranspose[ConstantArray[a,{1500,1500}]]",
    "h=Table[Sin[1.*i*j],{i,700},{j,700}]\nEigenvalues[h]\nEigenvectors[h]\nEigensystem[h]\nEigenvalues[I h+1.]\nSingularValueList[h]\nSingularValueDecomposition[h]\nQRDecomposition[h]\nSchurDecomposition[h]\nHessenbergDecomposition[h]\nEigenvalues[{h,IdentityMatrix[700]}]\nLinearSolve[h][Range[700]]\nOrthogonalize[h]\nLUDecomposition[h]\nCholeskyDecomposition[h.Transpose[h]+IdentityMatrix[700]]\nPseudoInverse[h]\nLeastSquares[h,h]\nMatrixExp[h]\nConjugateTranspose[I h]",
    "h=ConstantArray[0.5,{900,900}]+IdentityMatrix[900]\nh.h\nDet[h]\nInverse[h]\nMatrixRank[h]\nNorm[h,2]\nDiagonal[h]\nDiagonalMatrix[Range[3000]]\nIdentityMatrix[10^5]\nUpperTriangularize[h]\nLowerTriangularize[h]\nSquareMatrixQ[h]\nSymmetricMatrixQ[h]\nSymmetricMatrixQ[Array[a,{300,300}]]",
    "as=AssociationThread[l,l]\nKeys[as]\nValues[as]\nLookup[as,l]\nKeyExistsQ[as,7]\nKeyTake[as,l]\nKeyDrop[as,l]\nKeySelect[as,EvenQ]\nKeyMap[g,as]\nKeyValueMap[g,as]\nKeySort[as]\nKeySortBy[as,-#&]\nSort[as]\nNormal[as]\nDeleteMissing[as]\nMissingQ[as]\nAssociationQ[as]\nMap[g,as]",
    "as=Association[Map[#->g[#]&,l]]\nAssociationMap[g,l]\nMerge[{as,as},Total]\nGroupBy[l,EvenQ]\nGroupBy[l,g]\nCounts[b]\nCountsBy[l,EvenQ]\nPositionIndex[b]\nKeyUnion[{as,as}]\nKeyIntersection[{as,as}]\nKeyComplement[{as,as}]\nJoinAcross[Map[<|k->#|>&,Take[l,30000]],Map[<|k->#|>&,Take[l,30000]],Key[k]]\nJoinAcross[Map[<|k->1,g->#|>&,Take[l,3000]],Map[<|k->1,h->#|>&,Take[l,3000]],Key[k]]",
];
const TEXT: &[&str] = &[
    "StringLength[s]\nStringReverse[s]\nStringTake[s,7]\nStringTake[s,{1,-1,2}]\nStringDrop[s,7]\nStringPart[s,{1,2}]\nStringRepeat[s,3]\nStringRepeat[s,10^12]\nStringRotateLeft[s,7]\nStringRotateRight[s,7]\nStringPadLeft[\"a\",10^6]\nStringPadRight[\"a\",10^12]\nStringPartition[s,3]\nStringInsert[s,\"x\",7]\nStringReplacePart[s,\"x\",{3,4}]",
    "Characters[s]\nCharacterRange[\"a\",\"一\"]\nc=ToCharacterCode[s]\nFromCharacterCode[c]\nToUpperCase[s]\nToLowerCase[s]\nCapitalize[s]\nDecapitalize[s]\nAlphabet[]\nStringQ[s]\nLetterQ[s]\nDigitQ[s]\nUpperCaseQ[s]\nLowerCaseQ[s]\nEditDistance[s,s]\nHammingDistance[s,s]",
    "StringJoin[Characters[s]]\nStringExpression[s,x,s]\nStringRiffle[Characters[s]]\nStringRiffle[Range[300000],\",\"]\nToString[Range[300000]]\nToExpression[ToString[Range[30000]]]\nToExpression[StringRepeat[\"1+\",50000]<>\"1\"]\nSyntaxQ[StringRepeat[\"(\",100000]]\nTemplateApply[StringRepeat[\"``\",30000],Range[30000]]",
    "StringMatchQ[s,___~~\"c\"]\nStringContainsQ[s,\"aab\"]\nStringFreeQ[s,x_~~x_]\nStringStartsQ[s,\"ab\"..]\nStringEndsQ[s,\"b\"]\nStringCount[s,\"a\"~~_]\nStringPosition[s,\"b\"]\nStringCases[s,LetterCharacter..]\nStringCases[s,x:\"ab\":>g[x]]\nStringReplace[s,{\"a\"->\"b\",\"b\"->\"a\"}]\nStringDelete[s,\"a\"]\nStringSplit[s,\"b\"]\nStringTrim[s,(\"a\"|\"b\")..]",
    "StringMatchQ[s,RegularExpression[\"(a*)*(a|b)*(a?b?)*c\"]]\nStringCases[s,RegularExpression[\"(?:(?:ab){1,99}){1,40}c\"]]\nStringContainsQ[s,RegularExpression[\"(a|b)*\\\\1\\\\1c\"]]\nStringPosition[s,__~~\"c\"]\nStringPosition[s,__]",
];
#[test]
fn forms() {
    all(FORMS);
}
#[test]
fn numbers() {
    all(NUMBERS);
}
#[test]
fn algebra() {
    all(ALGEBRA);
}
#[test]
fn lists() {
    all(LISTS);
}
#[test]
fn searches() {
    all(SEARCHES);
}
#[test]
fn programs() {
    all(PROGRAMS);
}
#[test]
fn data() {
    after(FLAT, DATA[..5].iter());
}
#[test]
fn more_data() {
    after(FLAT, DATA[5..10].iter());
}
#[test]
fn numbers_and_matrices() {
    after(FLAT, DATA[10..19].iter());
}
#[test]
fn associations() {
    after(FLAT, DATA[19..].iter());
}
#[test]
fn texts() {
    after("s=StringRepeat[\"ab\",200000]", TEXT.iter());
}
/// Functions of functions, shorter texts and polynomials in several names.
const FORMS: &[&str] = &[
    "l=Range[200000];While[True,FoldWhile[Plus,0,l,#>=0&];FoldWhileList[Plus,0,l,#>=0&];SequenceFold[g,{1},l];SequenceFoldList[g,{1,2},l]]",
    "l=Range[200000];While[True,Comap[{g,h},l];ComapApply[{g,h},l];SubsetMap[Reverse,l,{1,2}];ArrayFilter[Total,l,2];CurryApplied[g,2][l][1];ReverseApplied[g][l,1]]",
    "m=Table[i j,{i,300},{j,300}];While[True,HermitianMatrixQ[m];PositiveDefiniteMatrixQ[m];PositiveSemidefiniteMatrixQ[m];NegativeDefiniteMatrixQ[m];NegativeSemidefiniteMatrixQ[m];IndefiniteMatrixQ[m]]",
    "PositiveDefiniteMatrixQ[Table[1/(i+j-1),{i,300},{j,300}]]",
    "s=StringRepeat[\"running nationally \",2000];While[True,StringReplaceList[s,\"n\"->\"m\"]]",
    "l=Range[200000];While[True,TextString[l];WordStem[Table[\"nationalization\",{3000}]];Interpreter[\"Number\"][\"12.5\"]]",
    "While[True,URLBuild[URLParse[\"https://a.org:8080/b/c?d=e&f=g#h\"]]]",
    "l=Table[<|\"a\"->Mod[i,7],\"b\"->i|>,{i,30000}];While[True,Query[GroupBy[\"a\"],Total,\"b\"][l];Dataset[l][Select[#b>3&],\"b\"]]",
    "SymmetricPolynomial[12,Table[x[i],{i,24}]]",
    "SymmetricReduction[Expand[(x+y+z+u+v)^20],{x,y,z,u,v}]",
    "n=1;While[True,n=n+1;p=Expand[(x+y+1)^n];{FactorSquareFree[p],FactorSquareFreeList[p],FromCoefficientRules[CoefficientRules[p,{x,y}],{x,y}],PolynomialExtendedGCD[x^n+a,x^2+b x+1,x]}]",
    "n=1;While[True,n=n+1;{ToRadicals[Root[#^4-n #-1&,1]],Root[#^2-n&,2],RootReduce[n/3]}]",
];
const COUNTS: &[&str] = &[
    "n=1;While[True,n=2n;{Precision[N[Pi,n]],Accuracy[N[Pi,n]],SetPrecision[Pi,n],SetAccuracy[E,n],RealDigits[Pi,10,n]}]",
    "RealDigits[1/(10^18+9)]",
    "RealDigits[Pi,10,10^7]",
    "l=Range[1000]/7.;While[True,Chop[l];Rationalize[l];Rationalize[l,10^-9]]",
    "While[True,{Log2[3^50000],Log10[1000]}]",
    "l=Range[-10^5,10^5];While[True,Positive[l];Negative[l];NonNegative[l];NonPositive[l]]",
    "ContinuedFraction[Pi,10^6]",
    "ContinuedFraction[Sqrt[10^40+1]]",
    "l=Table[2,{100000}];While[True,FromContinuedFraction[l]]",
    "Convergents[Table[k,{k,100000}]]",
    "x=3^50001;y=2^70000+1;While[True,ExtendedGCD[x,y];ChineseRemainder[{1,2},{x,y}]]",
    "IntegerPartitions[400]",
    "IntegerPartitions[10^9]",
    "IntegerPartitions[10^6,{10^3},{7,10^5}]",
    "PartitionsP[10^6]",
    "PartitionsQ[10^5]",
    "n=1;While[True,n=2n;{CatalanNumber[n],LucasL[n]}]",
    "LucasL[10^12]",
    "n=1;While[True,n=2n+1;{Fibonacci[Mod[n,10^5]],Divisible[n,3],PowerMod[3,n,n+2],Divisors[Mod[n,10^6]],DivisorSigma[2,Mod[n,10^6]+1],EulerPhi[Mod[n,10^6]],MoebiusMu[Mod[n,10^6]]}]",
    "While[True,PrimePi[10^7]+Prime[10^5]]",
    "NextPrime[10^3000]",
    "Divisors[(10^40+1)(10^50+7)(10^60+7)]",
    "x=Interval[{1,2}];While[True,x=IntervalUnion[IntervalIntersection[x+Interval[{0,1}],Interval[{1,9}]],Interval[{2,3}]];IntervalMemberQ[x,2];IntervalArithmetic[Plus,{x,1}]]",
    "Subfactorial[10^6]",
    "BernoulliB[10^5]",
    "BernoulliB[2000,x]",
    "EulerE[10^5]",
    "EulerE[2000,x]",
    "HarmonicNumber[10^7]",
    "HarmonicNumber[3000,3000]",
    "StirlingS1[5000,2500]",
    "StirlingS2[5000,2500]",
    "BellB[5000]",
    "LegendreP[5000,x]",
    "LegendreP[5000,0.3]",
    "ChebyshevT[10^5,x]",
    "ChebyshevU[10^5,1/3]",
    "HermiteH[10^5,x]",
    "LaguerreL[5000,x]",
    "LaguerreL[200,a,x]",
    "GegenbauerC[200,a,x]",
    "JacobiP[200,a,b,x]",
    "JacobiP[3000,1/2,1/3,x]",
    "p=Expand[(x+y+z+1)^20];While[True,MonomialList[p,{x,y,z}];CoefficientRules[p,{x,y,z}]]",
    "l=Range[10^5];While[True,l=BitXor[l,BitAnd[l,7]];BitOr[l,3];BitNot[l];BitLength[l];BitShiftLeft[l,2];BitShiftRight[l,1]]",
    "x=3^500000;While[True,x=BitXor[BitShiftLeft[x,1],x]]",
];
const MEASURES: &[&str] = &[
    "l=RandomReal[1,100000];While[True,Quantile[l,1/3];Quartiles[l];InterquartileRange[l];Skewness[l];Kurtosis[l];Standardize[l]]",
    "l=Range[3000];While[True,{GeometricMean[l],HarmonicMean[l],RootMeanSquare[l],MeanDeviation[l],MedianDeviation[l],Moment[l,3],CentralMoment[l,3]}]",
    "l=Table[Sqrt[k],{k,3000}];Correlation[l,Reverse[l]]",
    "m=Table[i^j,{i,200},{j,200}];Covariance[m]",
    "l=Range[20000];ListConvolve[l,l,{1,-1},0]",
    "l=Table[a[k],{k,3000}];ListCorrelate[l,l,1]",
    "v=Table[p[k],{k,24}];BooleanTable[Xor[Apply[Xor,v],Nand[p[1],p[2]]]]",
    "v=Table[p[k],{k,40}];{TautologyQ[Apply[Nand,v]],SatisfiableQ[Apply[And,v]]}",
    "e=p;Do[e=Implies[Nor[e,q[k]],Equivalent[e,r[k]]],{k,15}];While[True,TautologyQ[e];BooleanVariables[e]]",
];
const SESSION: &[&str] = &[
    "Reap[Do[Sow[k,Mod[k,1000]],{k,10^7}]]",
    "Reap[While[True,Reap[Sow[1];Sow[2,x]]]]",
    "While[True,Echo[1]]",
    "While[True,Off[f::a];On[f::a]]",
    "While[True,FailureQ[Failure[\"a\",<||>]];Activate[Inactivate[1+2+x]];Inactive[Plus][1,2]]",
    "Timing[While[True]]",
    "AbsoluteTiming[While[True]]",
    "RepeatedTiming[While[True]]",
    "TimeConstrained[While[True],100]",
    "MemoryConstrained[While[True],10^9]",
    "f=Compile[{x},x^2+1];While[True,f[2.]]",
    "While[True,Begin[\"a`\"];Context[];End[];BeginPackage[\"b`\"];EndPackage[]]",
    "While[True,Get[\"a\"];Needs[\"a`\"]]",
    "While[True,Names[\"*a*b*\"];Contexts[\"*\"]]",
    "While[True,Information[Mean]]",
    "SeedRandom[1];While[True,{RandomInteger[10^40],RandomReal[1,10],RandomChoice[{a,b}],RandomSample[Range[100]]}]",
    "RandomInteger[1,10^9]",
    "RandomComplex[1+I,10^9]",
    "RandomPrime[10^3000,10^6]",
    "RandomSample[Range[10^6],10^6]",
    "RandomReal[1,{1000,1000,1000}]",
    "While[True,Print[1]]",
    "While[True,Unique[x];Unique[];SymbolName[Symbol[\"x\"]];NameQ[\"x\"]]",
    "Module[{i=0},Label[a];i++;Goto[a]]",
    "While[True,CheckAbort[AbortProtect[WithCleanup[Abort[],1]],2]]",
    "f::a=\"x\";Check[While[True,Message[f::a]],1]",
    "f::a=\"x\";While[True,Quiet[Message[f::a]]]",
    "While[True,ParallelTable[i,{i,3}];ParallelDo[i,{i,3}];ParallelSum[i,{i,3}];ParallelProduct[i,{i,3}];ParallelMap[f,{1}];ParallelArray[f,3];Parallelize[1];ParallelEvaluate[1]]",
    "While[True,DistributeDefinitions[x];SetSharedVariable[x];SetSharedFunction[x];LaunchKernels[];CloseKernels[];PrintTemporary[x];Monitor[1,2];SessionTime[];Assert[False]]",
    "f[1]=2;f::a=\"x\";Default[f]=1;N[f[2]]:=3;Format[f[x_]]:=g[x];While[True,Messages[f];DefaultValues[f];NValues[f];FormatValues[f];Definition[f];FullDefinition[f];Format[f[3]];ToString[f[3]]]",
    "Format[f[x_]]:=f[{x,x}];ToString[f[1]]",
    "l=Range[10^6];While[True,OptionQ[l];BooleanQ[l];ByteCount[l];Signature[l]]",
    "While[True,Enclose[Confirm[$Failed]];Enclose[ConfirmBy[1,EvenQ]];Enclose[ConfirmMatch[1,_Symbol]];Enclose[ConfirmAssert[False]];Enclose[ConfirmQuiet[1]]]",
    "x=1;While[True,x//=f]",
    "Operate[p,f[x],3];Distribute[f@@Table[Plus@@Table[a[i,j],{i,9}],{j,9}]]",
    "While[True,Discard[Range[1000],EvenQ];ReplaceAt[{1,2},_->3,1];FlattenAt[{1,{2}},2]]",
    "Length[Table[If[OddQ[i],i,Nothing],{i,10^7}]]",
    "x=Splice[{1,2}];Length[Table[x,{10^7}]]",
    "Pause[10^9]",
    "Once[While[True]]",
    "While[True,Once[1]]",
    "Do[Once[Evaluate[f[i]]],{i,10^9}]",
    "VerificationTest[While[True],1]",
    "While[True,TestReport[{VerificationTest[1,1]}];BeginTestSection[];EndTestSection[]]",
    "Apply[Multinomial,Range[10^5]]",
    "While[True,Multinomial[100,200,300]]",
    "Quit[];Exit[]",
    "While[True,In[1]]",
    "f[n_]:=f[n+1];Trace[f[1]]",
    "While[True,Length[Trace[Table[i^2,{i,100}]+1]];TreeForm[a+b^2]]",
    // Folders and variables are refused here, which takes no time
    "If[False,SetDirectory[\"none\"];ResetDirectory[];Environment[\"HOME\"]];While[True,Directory[]]",
    "While[True,Check[NotebookDirectory[],1]]",
];
#[test]
fn every_function_is_tried() {
    let mut seen = std::collections::HashSet::new();
    for l in [NUMBERS, ALGEBRA, LISTS, SEARCHES, PROGRAMS, DATA, TEXT, FORMS, COUNTS, MEASURES, SESSION].concat().iter().flat_map(|p| p.split('\n')) {
        quod_expr::parse(l).unwrap().visit(&mut |t| {
            seen.extend(t.head_sym().map(|s| s.name().to_string()));
            true
        });
    }
    let r = Registry::new(&[]).unwrap();
    // Those that are not written yet refuse everything.
    let later = |n: &str| quod_kernel::session().input(&format!("{n}[x]")).unwrap().value().is_err_and(|r| r.kind == Kind::Unsupported);
    let missing: Vec<&str> = r.all().filter(|f| !f.is_inert() && !seen.contains(f.name()) && !later(f.name())).map(|f| f.name()).collect();
    assert!(missing.is_empty(), "nothing here uses {missing:?}");
}
#[test]
fn counting() {
    all(COUNTS);
}
#[test]
fn measures_and_statements() {
    all(MEASURES);
}
#[test]
fn sessions() {
    all(SESSION);
}
